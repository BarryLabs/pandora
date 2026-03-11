use crate::cli::Launcher;
use crate::config::Config;
use crate::crypto;
use crate::launchers::{cemu, citra, citron, dolphin, pcsx2, shadps4, steam, torzu, yuzu};
use crate::models::Game;
use crate::utils::{clear_dir, sanitize, unzip_file, zip_dir_with_settings};
use anyhow::{Context, Result, bail};
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use zip::write::FileOptions;

fn get_backup_dir(config: &Config, launcher: Launcher, game: &str) -> Result<PathBuf> {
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

pub fn find_games(config: &Config, launcher: Launcher) -> Result<Vec<Game>> {
    match launcher {
        Launcher::Cemu => cemu::find_cemu_games(Some(config)),
        Launcher::Citra => citra::find_citra_games(Some(config)),
        Launcher::Citron => citron::find_citron_games(Some(config)),
        Launcher::Dolphin => dolphin::find_dolphin_games(Some(config)),
        Launcher::Pcsx2 => pcsx2::find_pcsx2_games(Some(config)),
        Launcher::Shadps4 => shadps4::find_shadps4_games(Some(config)),
        Launcher::Steam => steam::find_steam_games(),
        Launcher::Torzu => torzu::find_torzu_games(Some(config)),
        Launcher::Yuzu => yuzu::find_yuzu_games(Some(config)),
    }
}

fn backup_single_file(src: &Path, dst: &Path, compression_level: i64) -> Result<()> {
    let file = fs::File::create(dst)?;
    let mut zip = zip::ZipWriter::new(file);

    let level = compression_level.clamp(0, 9);

    let options: FileOptions<()> = if level == 0 {
        FileOptions::default().compression_method(zip::CompressionMethod::Stored)
    } else {
        FileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(level))
    };

    let name = src
        .file_name()
        .context("Invalid file name...")?
        .to_string_lossy();
    zip.start_file(name, options)?;
    let mut f = fs::File::open(src)?;
    std::io::copy(&mut f, &mut zip)?;
    zip.finish()?;
    Ok(())
}

pub fn backup(
    config: &Config,
    launcher: Launcher,
    game: &str,
    encrypt: bool,
    keep_plaintext: bool,
    password: Option<&str>,
) -> Result<PathBuf> {
    let games = find_games(config, launcher)?;
    let target = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .with_context(|| format!("Game '{}' not found for {}", game, launcher))?;

    let backup_dir = get_backup_dir(config, launcher, &target.name)?;
    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let zip_file = backup_dir.join(format!("{}.zip", timestamp));

    if target.save_path.is_file() {
        backup_single_file(
            &target.save_path,
            &zip_file,
            config.backup.compression_level,
        )?;
    } else {
        zip_dir_with_settings(&target.save_path, &zip_file, &config.backup)?;
    }

    if !encrypt {
        return Ok(zip_file);
    }

    let pass = match password {
        Some(p) => p.to_string(),
        None => crypto::get_password_confirm().context("Failed to get encryption password...")?,
    };
    let enc_path = zip_file.with_extension("zip.enc");

    crypto::encrypt_file(&zip_file, &enc_path, &pass, &config.encryption)?;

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
    force_decrypt: bool,
    password: Option<&str>,
) -> Result<()> {
    let games = find_games(config, launcher)?;
    let target = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .with_context(|| format!("Game '{}' not found for {}", game, launcher))?;

    let backup_dir = get_backup_dir(config, launcher, &target.name)?;

    let backup_file = match backup_id {
        Some(id) => {
            let enc = backup_dir.join(format!("{}.zip.enc", id));
            let plain = backup_dir.join(format!("{}.zip", id));
            if enc.exists() {
                enc
            } else if plain.exists() {
                plain
            } else {
                bail!("Backup '{}' not found in {}", id, backup_dir.display())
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

    let (zip_path, _temp): (PathBuf, Option<tempfile::NamedTempFile>) =
        if is_encrypted || force_decrypt {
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

    if target.save_path.exists() {
        if target.save_path.is_file() {
            backup_single_file(
                &target.save_path,
                &safety_path,
                config.backup.compression_level,
            )?;
        } else {
            zip_dir_with_settings(&target.save_path, &safety_path, &config.backup)?;
        }
    }

    let is_file_backup = target.save_path.extension().is_some()
        || target.save_path.to_string_lossy().ends_with(".raw");

    let parent_dir = target
        .save_path
        .parent()
        .context("Invalid save path: no parent directory...")?;

    if !parent_dir.exists() {
        fs::create_dir_all(parent_dir)
            .with_context(|| format!("Failed to create directory: {}...", parent_dir.display()))?;
    }

    if is_file_backup {
        if target.save_path.exists() {
            fs::remove_file(&target.save_path)?;
        }
        unzip_file(&zip_path, parent_dir)?;
    } else {
        if target.save_path.exists() {
            clear_dir(&target.save_path)?;
        } else {
            fs::create_dir_all(&target.save_path)?;
        }
        unzip_file(&zip_path, &target.save_path)?;
    }

    Ok(())
}

pub fn list_backups(
    config: &Config,
    launcher: Launcher,
    game: &str,
) -> Result<Vec<(String, bool)>> {
    let backup_dir = get_backup_dir(config, launcher, game)?;
    let mut backups = Vec::new();

    let entries = match std::fs::read_dir(&backup_dir) {
        Ok(e) => e,
        Err(_) => return Ok(backups),
    };

    for entry in entries.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_string();

        if name.contains("auto_") {
            continue;
        }

        if name.ends_with(".zip.enc") {
            let id = name.trim_end_matches(".zip.enc").to_string();
            backups.push((id, true));
        } else if name.ends_with(".zip") {
            let id = name.trim_end_matches(".zip").to_string();
            backups.push((id, false));
        }
    }

    backups.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(backups)
}

pub fn delete(config: &Config, launcher: Launcher, game_name: &str, backup_id: &str) -> Result<()> {
    let backup_dir = get_backup_dir(config, launcher, game_name)?;

    let enc_path = backup_dir.join(format!("{}.zip.enc", backup_id));
    let plain_path = backup_dir.join(format!("{}.zip", backup_id));

    let backup_path = if enc_path.exists() {
        enc_path
    } else if plain_path.exists() {
        plain_path
    } else {
        anyhow::bail!("Backup not found: {}...", backup_id);
    };

    if backup_path.is_dir() {
        std::fs::remove_dir_all(&backup_path)?;
    } else {
        std::fs::remove_file(&backup_path)?;
    }

    Ok(())
}
