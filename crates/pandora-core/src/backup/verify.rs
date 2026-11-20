//! Checking backups against their checksums, and diffing them against the saves on disk.

use super::restore::{find_backup, pick_archive};
use super::{
    ChecksumStatus, Config, Game, Launcher, Path, PathBuf, Result, archive, backup_dir_path,
    backup_dirs, checksum_status, find_game, fs, games_with_backups, list_backups,
};

/// True when the saves are newer than the newest backup.
///
/// A game with no backup at all is always out of date.
pub fn is_outdated(config: &Config, launcher: Launcher, game: &Game) -> Result<bool> {
    let backups = list_backups(config, launcher, &game.name)?;

    let Some(latest) = backups.first() else {
        return Ok(true);
    };

    let dirs = backup_dirs(config, launcher, &game.name);
    let Some(archive) = find_backup(&dirs, &latest.id) else {
        return Ok(true);
    };

    let backup_time = archive.metadata().and_then(|m| m.modified()).ok();
    let save_time = newest_save_time(&game.save_path, game.files.as_deref());

    Ok(match (save_time, backup_time) {
        (Some(save), Some(backup)) => save > backup,
        _ => true,
    })
}

/// The newest modification time among the save files.
fn newest_save_time(save_path: &Path, files: Option<&[String]>) -> Option<std::time::SystemTime> {
    if let Some(files) = files {
        return files
            .iter()
            .filter_map(|name| save_path.join(name).metadata().ok())
            .filter(std::fs::Metadata::is_file)
            .filter_map(|metadata| metadata.modified().ok())
            .max();
    }

    if save_path.is_file() {
        return save_path
            .metadata()
            .ok()
            .and_then(|metadata| metadata.modified().ok());
    }

    walkdir::WalkDir::new(save_path)
        .into_iter()
        .filter_map(std::result::Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| entry.metadata().ok())
        .filter_map(|metadata| metadata.modified().ok())
        .max()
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
            let dirs = backup_dirs(config, launcher, &game);
            let archive = find_backup(&dirs, &entry.id).unwrap_or_else(|| {
                dirs.first().map_or_else(
                    || backup_dir_path(config, launcher, &game).join(format!("{}.zip", entry.id)),
                    |dir| dir.join(format!("{}.zip", entry.id)),
                )
            });

            let status = checksum_status(&archive).unwrap_or(ChecksumStatus::Missing);

            checks.push(BackupCheck {
                launcher,
                game: game.clone(),
                id: entry.id,
                archive,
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

    // What is in the backup.
    let old = archive::list_entries(&archive)?;

    let mut difference = Difference {
        added: Vec::new(),
        removed: Vec::new(),
        changed: Vec::new(),
    };

    // What is on disk now.
    let mut current: Vec<(String, u64)> = Vec::new();
    for file in walk_files(&found.save_path) {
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
fn walk_files(dir: &Path) -> Vec<FoundFile> {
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
            for nested in walk_files(&path) {
                files.push(FoundFile {
                    name: format!("{name}/{}", nested.name),
                    path: nested.path,
                });
            }
        }
    }

    files
}
