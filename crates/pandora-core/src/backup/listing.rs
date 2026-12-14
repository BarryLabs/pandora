//! Reading backups without changing them: listing, describing, and finding them.

use super::restore::{manifest_destination, pick_archive};
use super::{
    Config, Context, Launcher, Path, PathBuf, Result, backup_dirs, backup_root, crypto, find_game,
    fs, manifest,
};

/// Metadata for a single backup archive.
#[derive(Clone, Debug)]
pub struct BackupEntry {
    /// Timestamp / filename stem of the backup.
    pub id: String,
    /// Whether the archive is encrypted.
    pub encrypted: bool,
    /// Human-readable modification time of the archive.
    pub created: String,
    /// Archive size in bytes.
    pub size: u64,
    /// The archive itself. Listing already knows where it is, so nothing has
    /// to look for it again.
    pub archive: PathBuf,
}

/// List all backups for a game, sorted newest to oldest by timestamp.
#[allow(clippy::case_sensitive_file_extension_comparisons)]
pub fn list_backups(config: &Config, launcher: Launcher, game: &str) -> Result<Vec<BackupEntry>> {
    let mut backups: Vec<BackupEntry> = Vec::new();

    for backup_dir in backup_dirs(config, launcher, game) {
        let Ok(entries) = fs::read_dir(&backup_dir) else {
            continue;
        };

        for entry in entries.filter_map(std::result::Result::ok) {
            let name = entry.file_name().to_string_lossy().to_string();

            if is_internal_name(&name) {
                continue;
            }

            let lower = name.to_ascii_lowercase();
            let (id, encrypted) = if lower.ends_with(".zip.enc") {
                (name[..name.len() - ".zip.enc".len()].to_string(), true)
            } else if lower.ends_with(".zip") {
                (name[..name.len() - ".zip".len()].to_string(), false)
            } else {
                continue;
            };

            let size = entry.metadata().map_or(0, |m| m.len());
            let created = entry
                .metadata()
                .and_then(|m| m.modified())
                .map(fmt_modified_time)
                .unwrap_or_default();
            let archive = entry.path();

            match backups.iter_mut().find(|b| b.id == id) {
                Some(existing) => {
                    // A locked copy is the one to use, so it wins when both
                    // are there.
                    if encrypted {
                        existing.encrypted = true;
                        existing.size = size;
                        existing.created = created;
                        existing.archive = archive;
                    }
                }
                None => backups.push(BackupEntry {
                    id,
                    encrypted,
                    created,
                    size,
                    archive,
                }),
            }
        }
    }

    backups.sort_by(|a, b| compare_newest_first(&a.id, &b.id));
    Ok(backups)
}

/// Order two backup IDs newest first.
///
/// An ID is a timestamp, such as `20261128_201701`. When two backups are made in
/// the same second, the second one gets a number on the end: `_1`, `_2`, and so
/// on. Those numbers have to be compared as numbers, or `_10` would sort before
/// `_2` and the retention rules would keep the wrong backups.
pub(super) fn compare_newest_first(a: &str, b: &str) -> std::cmp::Ordering {
    let (a_base, a_num) = split_collision_suffix(a);
    let (b_base, b_num) = split_collision_suffix(b);

    b_base.cmp(a_base).then(b_num.cmp(&a_num))
}

/// Split `20261128_201701_10` into `20261128_201701` and `10`. An ID with no
/// numeric suffix is `(id, 0)`, so the first backup of a second sorts last.
fn split_collision_suffix(id: &str) -> (&str, u32) {
    if let Some((base, suffix)) = id.rsplit_once('_')
        && let Ok(number) = suffix.parse::<u32>()
        && !base.is_empty()
        && base.len() >= 15
    {
        return (base, number);
    }
    (id, 0)
}

/// True when a file name is one of Pandora's backup archives.
///
/// Both the plaintext (`.zip`) and the encrypted (`.zip.enc`) variants are
/// recognised, whatever the casing.
#[allow(clippy::case_sensitive_file_extension_comparisons)]
pub(super) fn is_backup_archive_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".zip") || lower.ends_with(".zip.enc")
}

/// True when a file is one of Pandora's own working files, such as the safety
/// copy made before a restore. Those are never listed as backups.
pub(super) fn is_internal_name(name: &str) -> bool {
    name.starts_with("auto_")
}

/// True when the path names an encrypted archive.
#[must_use]
pub fn is_encrypted_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("enc"))
}

fn fmt_modified_time(time: std::time::SystemTime) -> String {
    let dt = chrono::DateTime::<chrono::Local>::from(time);
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Locate an existing backup by id, preferring the encrypted variant.
///
/// The id has to be a plain name. Anything that could point at another folder
/// is refused, so an id can never reach outside the backup folder.
#[must_use]
pub fn resolve_backup_path(
    backup_dir: &std::path::Path,
    backup_id: &str,
) -> Option<std::path::PathBuf> {
    if !is_plain_name(backup_id) {
        return None;
    }

    let enc = backup_dir.join(format!("{backup_id}.zip.enc"));
    let plain = backup_dir.join(format!("{backup_id}.zip"));
    if enc.exists() {
        Some(enc)
    } else if plain.exists() {
        Some(plain)
    } else {
        None
    }
}

/// True when a name is a single file name, with nothing that could point at
/// another folder.
pub(super) fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
}

/// A preview of what a restore would do, without touching any files.
#[derive(Debug, Clone)]
pub struct RestorePreview {
    /// The archive that would be restored.
    pub archive: PathBuf,
    /// How many entries the archive holds.
    ///
    /// This is `None` for an encrypted archive when no password was given,
    /// because counting the entries requires decrypting it first.
    pub entries: Option<usize>,
    /// Whether the archive is encrypted.
    pub encrypted: bool,
    /// The game, when it can be found.
    pub game: Option<crate::Game>,
    /// Where the saves would go.
    pub target: PathBuf,
    /// What the backup holds, when the archive says.
    pub manifest: Option<manifest::Manifest>,
}

/// Inspect a restore candidate without writing anything.
///
/// Returns the archive path, the number of entries it contains, whether it is
/// encrypted, and where the saves would go.
pub fn describe_restore(
    config: &Config,
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
    password: Option<&str>,
) -> Result<RestorePreview> {
    let found = find_game(config, launcher, game).ok();
    let name = found
        .as_ref()
        .map_or_else(|| game.to_string(), |g| g.name.clone());

    let backup_dirs = backup_dirs(config, launcher, &name);

    let backup_file = pick_archive(&backup_dirs, backup_id)?;

    let is_encrypted = is_encrypted_path(&backup_file);

    let entries = count_zip_entries(&backup_file, is_encrypted, config, password)?;

    let stored_manifest = manifest::read_with_password(config, &backup_file, password)?;

    let target = found
        .as_ref()
        .map(|g| g.save_path.clone())
        .or_else(|| {
            stored_manifest
                .as_ref()
                .filter(|m| {
                    m.location
                        .as_ref()
                        .is_none_or(|loc| loc.resolve().is_some())
                })
                .map(manifest_destination)
        })
        .unwrap_or_default();

    let manifest =
        stored_manifest.or_else(|| found.as_ref().map(|g| manifest::Manifest::new(launcher, g)));

    Ok(RestorePreview {
        archive: backup_file,
        entries,
        encrypted: is_encrypted,
        game: found,
        target,
        manifest,
    })
}

fn count_zip_entries(
    backup_file: &std::path::Path,
    is_encrypted: bool,
    config: &Config,
    password: Option<&str>,
) -> Result<Option<usize>> {
    if is_encrypted {
        let Some(pass) = password else {
            return Ok(None);
        };

        let temp = tempfile::tempdir()?;
        let zip_path = temp.path().join("backup.zip");
        self::crypto::decrypt_file(backup_file, &zip_path, pass, &config.encryption)
            .context("Decryption failed - wrong password or corrupted file...")?;

        let file = fs::File::open(&zip_path)?;
        let archive = zip::ZipArchive::new(file)?;
        return Ok(Some(entry_count(&archive)));
    }

    let file = fs::File::open(backup_file)?;
    let archive = zip::ZipArchive::new(file)?;
    Ok(Some(entry_count(&archive)))
}

/// How many files an archive holds. The manifest does not count.
pub(super) fn entry_count(archive: &zip::ZipArchive<fs::File>) -> usize {
    archive.len().saturating_sub(usize::from(
        archive
            .file_names()
            .filter_map(std::result::Result::ok)
            .any(|name| name == manifest::MANIFEST_NAME),
    ))
}

/// Every game that has backups, whether it is installed or not.
///
/// The games are found by looking in the backup folder, so a game that was
/// uninstalled still has its backups counted.
pub fn games_with_backups(config: &Config) -> Result<Vec<(Launcher, String)>> {
    let base = backup_root(config);

    let mut games = Vec::new();

    let Ok(launchers) = fs::read_dir(&base) else {
        return Ok(games);
    };

    for launcher_dir in launchers.filter_map(std::result::Result::ok) {
        if !launcher_dir.path().is_dir() {
            continue;
        }

        let name = launcher_dir.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let Some(launcher) = Launcher::ALL
            .iter()
            .copied()
            .find(|l| l.to_string() == name)
        else {
            continue;
        };

        let Ok(games_in) = fs::read_dir(launcher_dir.path()) else {
            continue;
        };

        for game in games_in.filter_map(std::result::Result::ok) {
            if !game.path().is_dir() {
                continue;
            }
            let game_name = game.file_name();
            let Some(game_name) = game_name.to_str() else {
                continue;
            };
            games.push((launcher, game_name.to_string()));
        }
    }

    games.sort();
    Ok(games)
}
