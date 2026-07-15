use crate::cli::Launcher;
use crate::config::Config;
use crate::crypto;
use crate::utils::{
    backup_single_file, clear_dir, sanitize, unzip_file, verify_checksum, write_checksum,
    zip_dir_with_settings,
};
use anyhow::{Context, Result, bail};
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub fn get_backup_dir(config: &Config, launcher: Launcher, game: &str) -> Result<PathBuf> {
    let base = if let Some(ref backup_dir) = config.paths.backup_dir {
        backup_dir.clone()
    } else {
        dirs::data_dir()
            .context("Could not determine data directory...")?
            .join("pandora/backups")
    };

    let path = base.join(launcher.to_string()).join(sanitize(game));
    fs::create_dir_all(&path)?;
    Ok(path)
}

pub fn backup(
    config: &Config,
    launcher: Launcher,
    game: &str,
    output: Option<&Path>,
    encrypt: bool,
    keep_plaintext: bool,
    password: Option<&str>,
) -> Result<PathBuf> {
    let games = launcher.find_games(Some(config))?;
    let target = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .with_context(|| format!("Game '{}' not found for {}", game, launcher))?
        .save_path;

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

    if target.is_file() {
        backup_single_file(&target, &zip_file, config.backup.compression_level)?;
    } else {
        zip_dir_with_settings(&target, &zip_file, &config.backup)?;
    }

    // Write a sidecar checksum so restore can detect corruption.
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

    // Preserve the checksum on the encrypted archive.
    let _checksum = write_checksum(&enc_path)?;

    if !keep_plaintext {
        fs::remove_file(&zip_file)
            .with_context(|| format!("Failed to remove plaintext: {}...", zip_file.display()))?;
    }

    Ok(enc_path)
}

pub fn restore(
    config: &Config,
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
    decrypt: bool,
    password: Option<&str>,
) -> Result<()> {
    let games = launcher.find_games(Some(config))?;
    let target = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .with_context(|| format!("Game '{}' not found for {}", game, launcher))?
        .save_path;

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

    if !verify_checksum(&backup_file)? {
        bail!(
            "Backup checksum verification failed for {}. The archive may be corrupted...",
            backup_file.display()
        );
    }

    let lock_path = target.with_extension("pandora_restore_lock");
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

    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let safety_path = backup_dir.join(format!("auto_pre_restore_{}.zip", timestamp));

    if target.exists() {
        if target.is_file() {
            backup_single_file(&target, &safety_path, config.backup.compression_level)?;
        } else {
            zip_dir_with_settings(&target, &safety_path, &config.backup)?;
        }
    }

    let is_file_backup = target.extension().is_some() || target.to_string_lossy().ends_with(".raw");

    let parent_dir = target
        .parent()
        .context("Invalid save path: no parent directory...")?;

    if !parent_dir.exists() {
        fs::create_dir_all(parent_dir)
            .with_context(|| format!("Failed to create directory: {}...", parent_dir.display()))?;
    }

    if is_file_backup {
        if target.exists() {
            fs::remove_file(&target)?;
        }
        unzip_file(&zip_path, parent_dir)?;
    } else {
        if target.exists() {
            clear_dir(&target)?;
        } else {
            fs::create_dir_all(&target)?;
        }
        unzip_file(&zip_path, &target)?;
    }

    Ok(())
}

struct Lockfile {
    path: PathBuf,
}

impl Lockfile {
    fn new(path: &Path) -> Result<Self> {
        if path.exists() {
            bail!(
                "Restore already in progress or a previous restore failed. Remove {} to continue...",
                path.display()
            );
        }
        fs::write(path, format!("{}", std::process::id()))?;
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

#[derive(Clone)]
pub struct BackupEntry {
    pub id: String,
    pub encrypted: bool,
    pub created: String,
    pub size: u64,
}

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

fn fmt_modified_time(time: std::time::SystemTime) -> String {
    let dt = chrono::DateTime::<chrono::Local>::from(time);
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

fn resolve_backup_path(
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

pub fn describe_restore(
    config: &Config,
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
) -> Result<(std::path::PathBuf, usize, bool, crate::Game)> {
    let games = launcher.find_games(Some(config))?;
    let target = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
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
        let pass = crate::crypto::get_password()?;
        let temp = tempfile::NamedTempFile::with_suffix(".zip")?;
        zip_path = temp.path().to_path_buf();
        crate::crypto::decrypt_file(backup_file, &zip_path, &pass, &config.encryption)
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

    Ok(())
}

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
