//! Create, restore, list, and prune encrypted or plaintext save archives.

use self::archive::{backup_single_file, unzip_file, zip_dir_with_settings};
pub mod archive;
pub mod crypto;
pub mod integrity;

use self::integrity::{ChecksumStatus, checksum_status, sidecar_path, write_checksum};
use crate::Game;
use crate::cli::Launcher;
use crate::config::Config;
use anyhow::{Context, Result, bail};
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Replace characters that are illegal in file names with an underscore.
fn sanitize(name: &str) -> String {
    name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_")
}

/// Resolve a save entry by exact game name, falling back to a raw title ID for
/// launchers that use a title database.
fn resolve_game(config: &Config, launcher: Launcher, game: &str) -> Result<Game> {
    let games = launcher.find_games(Some(config))?;

    games
        .iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .cloned()
        .or_else(|| {
            if launcher.uses_title_db() {
                games
                    .iter()
                    .find(|g| {
                        launcher
                            .raw_id_from_name(&g.name)
                            .is_some_and(|id| id.eq_ignore_ascii_case(game))
                    })
                    .cloned()
            } else {
                None
            }
        })
        .with_context(|| format!("Game '{}' not found for {}.", game, launcher))
}

/// Copy the named files from `dir` into a new temporary folder, so they can be
/// archived or snapshotted without the rest of `dir`.
fn stage_files(dir: &Path, names: &[String]) -> Result<tempfile::TempDir> {
    let temp = tempfile::tempdir()?;
    for name in names {
        let from = dir.join(name);
        if !from.is_file() {
            bail!("Save file '{}' not found in {}...", name, dir.display());
        }
        fs::copy(&from, temp.path().join(name))?;
    }
    Ok(temp)
}

/// Restore an entry made of selected files. Only the files in the archive are
/// written. Everything else in `target` is left alone.
fn restore_selected_files(
    config: &Config,
    target: &Path,
    zip_path: &Path,
    backup_dir: &Path,
) -> Result<()> {
    fs::create_dir_all(target)
        .with_context(|| format!("Failed to create directory: {}...", target.display()))?;
    let parent = target
        .parent()
        .context("Invalid save path: no parent directory...")?;

    // Stage beside the target, so the moves below stay on one filesystem.
    let staging = tempfile::Builder::new()
        .prefix(".pandora-restore-")
        .tempdir_in(parent)
        .context("Failed to create staging directory...")?;
    let staged = staging.path().join("new");
    unzip_file(zip_path, &staged)
        .context("Failed to extract backup. Live saves were not modified...")?;

    let names: Vec<String> = fs::read_dir(&staged)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    if names.is_empty() {
        bail!("Backup contains no save files...");
    }

    // Keep a copy of the files this restore is about to replace.
    if config.backup.pre_restore_backup {
        let existing: Vec<String> = names
            .iter()
            .filter(|n| target.join(n).is_file())
            .cloned()
            .collect();
        if !existing.is_empty() {
            let timestamp = Local::now().format("%Y%m%d_%H%M%S");
            let safety_path = backup_dir.join(format!("auto_pre_restore_{}.zip", timestamp));
            let snapshot = stage_files(target, &existing)?;
            zip_dir_with_settings(snapshot.path(), &safety_path, &config.backup)?;
        }
    }

    // Move each file into place. A file it replaces is first moved into the staging
    // folder, so it can be put back if a later file fails.
    let aside = staging.path().join("old");
    fs::create_dir_all(&aside)?;
    let mut replaced: Vec<String> = Vec::new();
    let mut placed: Vec<String> = Vec::new();
    let mut outcome: Result<()> = Ok(());
    for name in &names {
        if let Err(e) = place_file(target, &staged, &aside, name, &mut replaced, &mut placed) {
            outcome = Err(e);
            break;
        }
    }

    if let Err(e) = outcome {
        for name in &placed {
            let _ = fs::remove_file(target.join(name));
        }
        for name in &replaced {
            if let Err(rollback) = fs::rename(aside.join(name), target.join(name)) {
                // Keep the staging folder so the previous files are not deleted.
                let kept = staging.keep();
                bail!(
                    "Restore failed ({}) and rollback failed ({}). Previous files are preserved in {}...",
                    e,
                    rollback,
                    kept.display()
                );
            }
        }
        return Err(e).context("Failed to restore save files. The previous files were put back...");
    }

    Ok(())
}

/// Move one restored file into `target`, first moving aside any file it replaces.
fn place_file(
    target: &Path,
    staged: &Path,
    aside: &Path,
    name: &str,
    replaced: &mut Vec<String>,
    placed: &mut Vec<String>,
) -> Result<()> {
    let dest = target.join(name);
    if dest.exists() {
        fs::rename(&dest, aside.join(name))
            .with_context(|| format!("Failed to move aside {}...", dest.display()))?;
        replaced.push(name.to_string());
    }
    fs::rename(staged.join(name), &dest).with_context(|| {
        format!(
            "Failed to move restored file into place: {}...",
            dest.display()
        )
    })?;
    placed.push(name.to_string());
    Ok(())
}

/// Return the directory used to store backups for a given launcher and game.
///
/// Honors the `PANDORA_BACKUP_PATH` environment variable (or the older
/// `PANDORA_BACKUP_DIR`), then falls back to `config.paths.backup_dir` and
/// finally the platform-specific data directory.
pub fn get_backup_dir(config: &Config, launcher: Launcher, game: &str) -> Result<PathBuf> {
    let base = crate::config::env_path(&["PANDORA_BACKUP_PATH", "PANDORA_BACKUP_DIR"])
        .or_else(|| config.paths.backup_dir.clone())
        .unwrap_or_else(|| {
            dirs::data_dir()
                .map(|d| d.join("pandora/backups"))
                .unwrap_or_else(|| PathBuf::from("backups"))
        });

    let path = base.join(launcher.to_string()).join(sanitize(game));
    fs::create_dir_all(&path)?;
    Ok(path)
}

/// Create a zip archive of the selected game's save data.
///
/// If `output` is `None`, the archive is written to the configured backup
/// directory. When `encrypt` is true, the zip is encrypted with a user-supplied
/// password and the plaintext copy is removed unless `keep_plaintext` is true.
pub fn backup(
    config: &Config,
    launcher: Launcher,
    game: &str,
    output: Option<&Path>,
    encrypt: bool,
    keep_plaintext: bool,
    password: Option<&str>,
) -> Result<PathBuf> {
    let entry = resolve_game(config, launcher, game)?;
    let target = entry.save_path.clone();

    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let (backup_dir, zip_name) = match output {
        Some(output) if output.is_dir() || output.extension().is_none() => {
            fs::create_dir_all(output)?;
            (output.to_path_buf(), format!("{}.zip", timestamp))
        }
        Some(output) => {
            let dir = output.parent().context("Invalid output path...")?;
            fs::create_dir_all(dir)?;
            let name = output
                .file_name()
                .context("Invalid output path...")?
                .to_string_lossy()
                .to_string();
            (dir.to_path_buf(), name)
        }
        None => (
            get_backup_dir(config, launcher, game)?,
            format!("{}.zip", timestamp),
        ),
    };

    let zip_file = backup_dir.join(zip_name);

    if let Some(files) = &entry.files {
        let selected = stage_files(&target, files)?;
        zip_dir_with_settings(selected.path(), &zip_file, &config.backup)?;
    } else if target.is_file() {
        backup_single_file(&target, &zip_file, config.backup.compression_level)?;
    } else {
        zip_dir_with_settings(&target, &zip_file, &config.backup)?;
    }

    let _checksum = write_checksum(&zip_file)?;

    if !encrypt {
        return Ok(zip_file);
    }

    let pass = match password {
        Some(p) => p.to_string(),
        None => crypto::get_password_confirm().context("Failed to get encryption password...")?,
    };
    let enc_path = zip_file.with_extension("zip.enc");

    crypto::encrypt_file(&zip_file, &enc_path, &pass, &config.encryption)?;

    let _checksum = write_checksum(&enc_path)?;

    if !keep_plaintext {
        fs::remove_file(&zip_file)
            .with_context(|| format!("Failed to remove plaintext: {}...", zip_file.display()))?;
        // The plaintext's checksum sidecar would otherwise be orphaned.
        let plain_sidecar = sidecar_path(&zip_file);
        if plain_sidecar.exists() {
            fs::remove_file(&plain_sidecar)?;
        }
    }

    Ok(enc_path)
}

/// Outcome of a successful restore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestoreReport {
    /// How the archive was verified before it was applied.
    pub checksum: ChecksumStatus,
}

/// Restore a game's save data from a backup archive.
///
/// If `backup_id` is `None`, the most recent backup is used. A safety backup of
/// the current save data is created before overwriting.
pub fn restore(
    config: &Config,
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
    decrypt: bool,
    password: Option<&str>,
) -> Result<()> {
    restore_with_report(config, launcher, game, backup_id, decrypt, password).map(|_| ())
}

/// Like [`restore`], but also reports how the archive was verified.
pub fn restore_with_report(
    config: &Config,
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
    decrypt: bool,
    password: Option<&str>,
) -> Result<RestoreReport> {
    let entry = resolve_game(config, launcher, game)?;
    let target = entry.save_path.clone();

    let backup_dir = get_backup_dir(config, launcher, game)?;

    let backup_file = match backup_id {
        Some(id) => {
            let enc = backup_dir.join(format!("{}.zip.enc", id));
            let plain = backup_dir.join(format!("{}.zip", id));
            if enc.exists() {
                enc
            } else if plain.exists() {
                plain
            } else {
                bail!("Backup '{}' not found in {}...", id, backup_dir.display())
            }
        }
        None => fs::read_dir(&backup_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                (name.ends_with(".zip") || name.ends_with(".zip.enc"))
                    && !name.starts_with("auto_pre_restore")
            })
            .max_by_key(|e| {
                e.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(UNIX_EPOCH)
            })
            .map(|e| e.path())
            .context("No backups found...")?,
    };

    let is_encrypted = backup_file.extension().map(|e| e == "enc").unwrap_or(false);

    let checksum = checksum_status(&backup_file)?;
    if checksum == ChecksumStatus::Mismatch {
        bail!(
            "Backup checksum verification failed for {}. The archive may be corrupted...",
            backup_file.display()
        );
    }

    // Append rather than replace the extension so "Game.A" and "Game.B" do not
    // share a lock file.
    let mut lock_name = target.as_os_str().to_owned();
    lock_name.push(".pandora_restore_lock");
    let lock_path = PathBuf::from(lock_name);
    let _lock = Lockfile::new(&lock_path)
        .with_context(|| format!("Could not create restore lock: {}...", lock_path.display()))?;

    let (zip_path, _temp): (PathBuf, Option<tempfile::NamedTempFile>) = if is_encrypted || decrypt {
        let pass = match password {
            Some(p) => p.to_string(),
            None => crypto::get_password().context("Failed to get decryption password...")?,
        };
        let temp = tempfile::NamedTempFile::with_suffix(".zip")?;
        let temp_path = temp.path().to_path_buf();
        crypto::decrypt_file(&backup_file, &temp_path, &pass, &config.encryption)
            .context("Decryption failed - wrong password or corrupted file...")?;
        (temp_path, Some(temp))
    } else {
        (backup_file.clone(), None)
    };

    if entry.files.is_some() {
        restore_selected_files(config, &target, &zip_path, &backup_dir)?;
        return Ok(RestoreReport { checksum });
    }

    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let safety_path = backup_dir.join(format!("auto_pre_restore_{}.zip", timestamp));

    if config.backup.pre_restore_backup && target.exists() {
        if target.is_file() {
            backup_single_file(&target, &safety_path, config.backup.compression_level)?;
        } else {
            zip_dir_with_settings(&target, &safety_path, &config.backup)?;
        }
    }

    let is_file_backup = is_file_restore(&zip_path, &target)?;

    let parent_dir = target
        .parent()
        .context("Invalid save path: no parent directory...")?;

    if !parent_dir.exists() {
        fs::create_dir_all(parent_dir)
            .with_context(|| format!("Failed to create directory: {}...", parent_dir.display()))?;
    }

    // Extract into a staging directory beside the target. Live saves are not
    // touched until extraction has fully succeeded. The staging directory is on
    // the same filesystem as the target, so the renames below do not copy data.
    let staging = tempfile::Builder::new()
        .prefix(".pandora-restore-")
        .tempdir_in(parent_dir)
        .context("Failed to create staging directory...")?;
    let staged_root = staging.path().join("new");
    unzip_file(&zip_path, &staged_root)
        .context("Failed to extract backup. Live saves were not modified...")?;

    let staged = if is_file_backup {
        single_file_in(&staged_root)?
    } else {
        staged_root
    };

    // Move the current saves into the staging directory, then move the new saves
    // into place. Old saves are removed when `staging` drops, so only a fully
    // successful restore discards them. If the second rename fails, the old saves
    // are moved back.
    let had_existing = target.exists();
    let old = staging.path().join("old");
    if had_existing {
        fs::rename(&target, &old).with_context(|| {
            format!(
                "Failed to move current saves aside: {}...",
                target.display()
            )
        })?;
    }

    if let Err(e) = fs::rename(&staged, &target) {
        if had_existing && let Err(rollback) = fs::rename(&old, &target) {
            // Keep the staging directory so the previous saves are not deleted.
            let kept = staging.keep();
            bail!(
                "Restore failed ({}) and rollback failed ({}). Previous saves are preserved in {}...",
                e,
                rollback,
                kept.display()
            );
        }
        return Err(e).with_context(|| {
            format!(
                "Failed to move restored saves into place: {}...",
                target.display()
            )
        });
    }

    Ok(RestoreReport { checksum })
}

/// Return the only regular file directly inside `dir`.
fn single_file_in(dir: &Path) -> Result<PathBuf> {
    let mut files = fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file());
    let first = files
        .next()
        .context("Backup archive contained no file...")?;
    if files.next().is_some() {
        bail!("Backup archive contained more than one file for a single-file save...");
    }
    Ok(first)
}

struct Lockfile {
    path: PathBuf,
}

impl Lockfile {
    fn new(path: &Path) -> Result<Self> {
        use std::io::Write as _;

        // `create_new` fails atomically if the file exists, so two restores
        // cannot both acquire the lock.
        let mut file = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => bail!(
                "Restore already in progress or a previous restore failed. Remove {} to continue...",
                path.display()
            ),
            Err(e) => return Err(e.into()),
        };
        file.write_all(std::process::id().to_string().as_bytes())?;
        Ok(Self {
            path: path.to_path_buf(),
        })
    }
}

impl Drop for Lockfile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Metadata for a single backup archive.
#[derive(Clone)]
pub struct BackupEntry {
    /// Timestamp / filename stem of the backup.
    pub id: String,
    /// Whether the archive is encrypted.
    pub encrypted: bool,
    /// Human-readable modification time of the archive.
    pub created: String,
    /// Archive size in bytes.
    pub size: u64,
}

/// List all backups for a game, sorted newest to oldest by timestamp.
pub fn list_backups(config: &Config, launcher: Launcher, game: &str) -> Result<Vec<BackupEntry>> {
    let backup_dir = get_backup_dir(config, launcher, game)?;
    let mut backups = Vec::new();

    let entries = match fs::read_dir(&backup_dir) {
        Ok(e) => e,
        Err(_) => return Ok(backups),
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_string();

        if name.contains("auto_") {
            continue;
        }

        let (id, encrypted) = if name.ends_with(".zip.enc") {
            (name.trim_end_matches(".zip.enc").to_string(), true)
        } else if name.ends_with(".zip") {
            (name.trim_end_matches(".zip").to_string(), false)
        } else {
            continue;
        };

        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        let created = entry
            .metadata()
            .and_then(|m| m.modified())
            .map(fmt_modified_time)
            .unwrap_or_default();

        backups.push(BackupEntry {
            id,
            encrypted,
            created,
            size,
        });
    }

    backups.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(backups)
}

fn is_file_restore(zip_path: &Path, target: &Path) -> Result<bool> {
    if target.exists() {
        return Ok(target.is_file());
    }

    let file = fs::File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    if archive.len() != 1 {
        return Ok(false);
    }
    let entry = archive.by_index(0)?;
    Ok(entry.is_file())
}

fn fmt_modified_time(time: std::time::SystemTime) -> String {
    let dt = chrono::DateTime::<chrono::Local>::from(time);
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Locate an existing backup by id, preferring the encrypted variant.
pub fn resolve_backup_path(
    backup_dir: &std::path::Path,
    backup_id: &str,
) -> Option<std::path::PathBuf> {
    let enc = backup_dir.join(format!("{}.zip.enc", backup_id));
    let plain = backup_dir.join(format!("{}.zip", backup_id));
    if enc.exists() {
        Some(enc)
    } else if plain.exists() {
        Some(plain)
    } else {
        None
    }
}

/// Inspect a restore candidate without writing anything.
///
/// Returns the archive path, the number of entries it contains, whether it is
/// encrypted, and the target game whose save data would be overwritten.
pub fn describe_restore(
    config: &Config,
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
) -> Result<(std::path::PathBuf, usize, bool, crate::Game)> {
    let games = launcher.find_games(Some(config))?;
    let target = games
        .iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .cloned()
        .or_else(|| {
            if launcher.uses_title_db() {
                games
                    .iter()
                    .find(|g| {
                        launcher
                            .raw_id_from_name(&g.name)
                            .is_some_and(|id| id.eq_ignore_ascii_case(game))
                    })
                    .cloned()
            } else {
                None
            }
        })
        .with_context(|| format!("Game '{}' not found for {}", game, launcher))?;

    let backup_dir = get_backup_dir(config, launcher, game)?;

    let backup_file = match backup_id {
        Some(id) => resolve_backup_path(&backup_dir, id)
            .with_context(|| format!("Backup '{}' not found in {}...", id, backup_dir.display()))?,
        None => fs::read_dir(&backup_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                (name.ends_with(".zip") || name.ends_with(".zip.enc"))
                    && !name.starts_with("auto_pre_restore")
            })
            .max_by_key(|e| {
                e.metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(UNIX_EPOCH)
            })
            .map(|e| e.path())
            .context("No backups found...")?,
    };

    let is_encrypted = backup_file.extension().map(|e| e == "enc").unwrap_or(false);

    let file_count = count_zip_entries(&backup_file, is_encrypted, config)?;

    Ok((backup_file, file_count, is_encrypted, target))
}

fn count_zip_entries(
    backup_file: &std::path::Path,
    is_encrypted: bool,
    config: &Config,
) -> Result<usize> {
    let zip_path: std::path::PathBuf;
    let _temp: Option<tempfile::NamedTempFile>;

    if is_encrypted {
        let pass = self::crypto::get_password()?;
        let temp = tempfile::NamedTempFile::with_suffix(".zip")?;
        zip_path = temp.path().to_path_buf();
        self::crypto::decrypt_file(backup_file, &zip_path, &pass, &config.encryption)
            .context("Decryption failed - wrong password or corrupted file...")?;
        _temp = Some(temp);
    } else {
        zip_path = backup_file.to_path_buf();
        _temp = None;
    }

    let file = fs::File::open(&zip_path)?;
    let archive = zip::ZipArchive::new(file)?;
    Ok(archive.len())
}

/// Delete a single backup archive and its sidecar checksum.
pub fn delete(config: &Config, launcher: Launcher, game_name: &str, backup_id: &str) -> Result<()> {
    let backup_dir = get_backup_dir(config, launcher, game_name)?;

    let Some(backup_path) = resolve_backup_path(&backup_dir, backup_id) else {
        bail!("Backup not found: {}...", backup_id);
    };

    if backup_path.is_dir() {
        fs::remove_dir_all(&backup_path)?;
    } else {
        fs::remove_file(&backup_path)?;
    }

    let sidecar = sidecar_path(&backup_path);
    if sidecar.exists() {
        fs::remove_file(&sidecar)?;
    }

    Ok(())
}

/// Remove old backups, keeping only the newest `retention_count`.
///
/// When `dry_run` is true, returns the ids that would be removed without
/// deleting any files.
pub fn prune(
    config: &Config,
    launcher: Launcher,
    game: &str,
    retention_count: usize,
    dry_run: bool,
) -> Result<Vec<String>> {
    let backups = list_backups(config, launcher, game)?;

    if backups.len() <= retention_count {
        return Ok(Vec::new());
    }

    let mut removed = Vec::new();
    for entry in &backups[retention_count..] {
        removed.push(entry.id.clone());
        if !dry_run {
            delete(config, launcher, game, &entry.id)?;
        }
    }

    Ok(removed)
}
