//! Checking backups against their checksums, and diffing them against the saves on disk.

use super::restore::pick_archive;
use super::{
    BackupEntry, ChecksumStatus, Config, Context, Game, Launcher, Result, archive, backup_dirs,
    checksum_status, crypto, find_game, fs, games_with_backups, is_encrypted_path, list_backups,
};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The newest modification time among a game's save files.
///
/// Honors `Game.files` when a game only owns part of a shared folder, and
/// looks inside directory save paths rather than only at the folder itself.
#[must_use]
pub fn newest_save_time(game: &Game) -> Option<SystemTime> {
    save_stats(game).newest
}

/// True when the saves are newer than the newest backup.
///
/// A game with no backup at all is always out of date.
pub fn is_outdated(config: &Config, launcher: Launcher, game: &Game) -> Result<bool> {
    let backups = list_backups(config, launcher, &game.name)?;
    Ok(is_outdated_at(save_stats(game).newest, &backups))
}

/// True when saves that last changed at `save_time` are newer than the newest
/// of `backups`.
///
/// `backups` is newest first, the way [`list_backups`] returns them, and each
/// entry already says where its archive is, so nothing is looked up twice. A
/// game with no backup at all is always out of date. Callers that have
/// already walked the saves pass the time they found, so the saves are not
/// read a second time to answer this.
#[must_use]
pub fn is_outdated_at(save_time: Option<SystemTime>, backups: &[BackupEntry]) -> bool {
    let Some(latest) = backups.first() else {
        return true;
    };

    let backup_time = backup_time(latest);

    match (save_time, backup_time) {
        (Some(save), Some(backup)) => save > backup,
        _ => true,
    }
}

/// When a backup was made, from its timestamp name.
///
/// The name is the local time the backup was made, so it is used instead of
/// the file's modification time: a backup copied or synced from another
/// machine keeps the same age. Custom-named backups fall back to the file's
/// modification time.
fn backup_time(entry: &BackupEntry) -> Option<SystemTime> {
    let base = entry
        .id
        .rsplit_once('_')
        .filter(|(base, suffix)| base.len() >= 15 && suffix.bytes().all(|b| b.is_ascii_digit()))
        .map_or(entry.id.as_str(), |(base, _)| base);

    if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(base, "%Y%m%d_%H%M%S") {
        use chrono::TimeZone as _;
        return chrono::Local
            .from_local_datetime(&naive)
            .earliest()
            .map(SystemTime::from);
    }

    entry.archive.metadata().and_then(|m| m.modified()).ok()
}

/// What a game's saves are on disk.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct SaveStats {
    /// How many save files there are.
    pub(super) files: usize,
    /// How many bytes they take up.
    pub(super) bytes: u64,
    /// When the newest of them changed, if that can be told.
    pub(super) newest: Option<SystemTime>,
}

impl SaveStats {
    fn add(&mut self, metadata: &std::fs::Metadata) {
        self.files += 1;
        self.bytes += metadata.len();
        if let Ok(modified) = metadata.modified() {
            self.newest = Some(self.newest.map_or(modified, |newest| newest.max(modified)));
        }
    }
}

/// Count, measure and date a game's save files in one walk.
///
/// All three read the same folder entries, so they are done together instead
/// of walking the saves again for each answer.
pub(super) fn save_stats(game: &Game) -> SaveStats {
    let mut stats = SaveStats::default();

    if let Some(files) = &game.files {
        for name in files {
            if let Ok(metadata) = game.save_path.join(name).metadata()
                && metadata.is_file()
            {
                stats.add(&metadata);
            }
        }
        return stats;
    }

    if game.save_path.is_file() {
        if let Ok(metadata) = game.save_path.metadata() {
            stats.add(&metadata);
        }
        return stats;
    }

    for entry in walkdir::WalkDir::new(&game.save_path)
        .into_iter()
        .filter_map(std::result::Result::ok)
        .filter(|entry| entry.file_type().is_file())
    {
        if let Ok(metadata) = entry.metadata() {
            stats.add(&metadata);
        }
    }

    stats
}

/// The result of checking one backup against its checksum.
#[derive(Debug, Clone)]
pub struct BackupCheck {
    /// The launcher the backup belongs to.
    pub launcher: Launcher,
    /// The game the backup belongs to.
    pub game: String,
    /// The backup's ID.
    pub id: String,
    /// The archive that was checked.
    pub archive: PathBuf,
    /// How it checked out.
    pub status: ChecksumStatus,
}

/// Check every backup against its checksum.
///
/// Nothing is changed. A backup with no checksum file is reported as
/// `Missing`, because there was nothing to check it against.
pub fn verify_backups(
    config: &Config,
    launcher: Option<Launcher>,
    game: Option<&str>,
) -> Result<Vec<BackupCheck>> {
    let games = match (launcher, game) {
        (Some(launcher), Some(game)) => vec![(launcher, game.to_string())],
        (Some(launcher), None) => games_with_backups(config)?
            .into_iter()
            .filter(|(l, _)| *l == launcher)
            .collect(),
        (None, Some(game)) => games_with_backups(config)?
            .into_iter()
            .filter(|(_, g)| g == game)
            .collect(),
        (None, None) => games_with_backups(config)?,
    };

    let mut checks = Vec::new();

    for (launcher, game) in games {
        for entry in list_backups(config, launcher, &game)? {
            let status = checksum_status(&entry.archive)?;

            checks.push(BackupCheck {
                launcher,
                game: game.clone(),
                id: entry.id,
                archive: entry.archive,
                status,
            });
        }
    }

    Ok(checks)
}

/// How a file changed since the last backup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// The file is new.
    Added,
    /// The file is gone.
    Removed,
    /// The file changed.
    Changed,
}

/// What changed between the last backup and the saves on disk.
#[derive(Debug, Clone)]
pub struct Difference {
    /// The files that are new.
    pub added: Vec<String>,
    /// The files that are gone.
    pub removed: Vec<String>,
    /// The files that changed.
    pub changed: Vec<String>,
}

impl Difference {
    /// True when nothing changed.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }
}

/// Compare the saves on disk with the newest backup.
///
/// The comparison is by name and size. It does not read the files, so it stays
/// quick even for a large save folder, and it gives the same answer on a
/// machine in another time zone.
pub fn diff_since_last_backup(
    config: &Config,
    launcher: Launcher,
    game: &str,
) -> Result<Difference> {
    let found = find_game(config, launcher, game)?;
    let backup_dirs = backup_dirs(config, launcher, &found.name);
    let archive = pick_archive(&backup_dirs, None)?;

    // A locked backup must be unlocked before its entries can be listed.
    let unlocked;
    let plain;
    let zip_path: &Path = if is_encrypted_path(&archive) {
        let pass = crypto::get_password().context("Failed to get the decryption password...")?;
        unlocked = tempfile::tempdir().context("Failed to make a temporary folder...")?;
        plain = unlocked.path().join("backup.zip");
        crypto::decrypt_file(&archive, &plain, &pass, &config.encryption)?;
        &plain
    } else {
        &archive
    };

    let old = archive::list_entries(zip_path)?;

    let mut difference = Difference {
        added: Vec::new(),
        removed: Vec::new(),
        changed: Vec::new(),
    };

    let mut current: Vec<(String, u64)> = Vec::new();
    for file in walk_files(&found.save_path, found.files.as_deref()) {
        let Ok(meta) = fs::metadata(&file.path) else {
            continue;
        };
        current.push((file.name, meta.len()));
    }

    for file in &old {
        match current.iter().find(|c| c.0 == file.name) {
            None => difference.removed.push(file.name.clone()),
            Some((_, size)) if *size != file.size => {
                difference.changed.push(file.name.clone());
            }
            Some(_) => {}
        }
    }

    for (name, _) in &current {
        if !old.iter().any(|file| &file.name == name) {
            difference.added.push(name.clone());
        }
    }

    difference.added.sort();
    difference.removed.sort();
    difference.changed.sort();

    Ok(difference)
}

/// A file in a save folder.
struct FoundFile {
    /// The path inside the save folder.
    name: String,
    /// Where the file is.
    path: PathBuf,
}

/// Every file in a folder, with the path inside it.
///
/// A game with `files` only backs up that subset of a shared folder, so only
/// those files are compared with the backup.
fn walk_files(dir: &Path, only: Option<&[String]>) -> Vec<FoundFile> {
    if let Some(names) = only {
        return names
            .iter()
            .map(|name| FoundFile {
                name: name.clone(),
                path: dir.join(name),
            })
            .collect();
    }

    if dir.is_file() {
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        return vec![FoundFile {
            name,
            path: dir.to_path_buf(),
        }];
    }

    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return files;
    };

    for entry in entries.filter_map(std::result::Result::ok) {
        let path = entry.path();
        let Ok(relative) = path.strip_prefix(dir) else {
            continue;
        };
        let name = relative.to_string_lossy().replace('\\', "/");

        if path.is_file() {
            files.push(FoundFile {
                name,
                path: path.clone(),
            });
        } else if path.is_dir() {
            for nested in walk_files(&path, None) {
                files.push(FoundFile {
                    name: format!("{name}/{}", nested.name),
                    path: nested.path,
                });
            }
        }
    }

    files
}

#[cfg(test)]
mod tests {
    use super::is_outdated_at;
    use crate::backup::BackupEntry;
    use std::time::{Duration, SystemTime};

    #[test]
    fn a_copied_backup_keeps_its_original_age() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("20200101_120000.zip");
        std::fs::write(&archive, b"old").unwrap();
        std::fs::OpenOptions::new()
            .write(true)
            .open(&archive)
            .unwrap()
            .set_modified(SystemTime::now() + Duration::from_hours(24))
            .unwrap();

        let entry = BackupEntry {
            id: "20200101_120000".to_string(),
            created: String::new(),
            size: 3,
            encrypted: false,
            archive,
        };

        assert!(
            is_outdated_at(
                Some(SystemTime::now() - Duration::from_secs(3600)),
                &[entry]
            ),
            "a recent save must be newer than a 2020 backup even if the file was copied today"
        );
    }
}
