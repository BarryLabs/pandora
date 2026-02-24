use crate::cli::Launcher;
use crate::crypto;
use crate::launchers::{citra, dolphin, pcsx2, steam, torzu, yuzu};
use crate::models::Game;
use crate::utils::{clear_dir, sanitize, unzip_file, zip_dir};
use anyhow::{Context, Result, bail};
use chrono::Local;
use dirs;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use zip::write::FileOptions;

fn get_backup_dir(launcher: Launcher, game: &str) -> Result<PathBuf> {
    let base = dirs::data_dir()
        .context("Could not determine data directory")?
        .join("pandora/backups")
        .join(launcher.to_string())
        .join(sanitize(game));
    fs::create_dir_all(&base)?;
    Ok(base)
}

pub fn find_games(launcher: Launcher) -> Result<Vec<Game>> {
    match launcher {
        Launcher::Citra => citra::find_citra_games(),
        Launcher::Dolphin => dolphin::find_dolphin_games(),
        Launcher::Pcsx2 => pcsx2::find_pcsx2_games(),
        Launcher::Steam => steam::find_steam_games(),
        Launcher::Torzu => torzu::find_torzu_games(),
        Launcher::Yuzu => yuzu::find_yuzu_games(),
    }
}

fn backup_single_file(src: &Path, dst: &Path) -> Result<()> {
    let file = fs::File::create(dst)?;
    let mut zip = zip::ZipWriter::new(file);
    let options: FileOptions<()> =
        FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let name = src
        .file_name()
        .context("Invalid file name")?
        .to_string_lossy();
    zip.start_file(name, options)?;
    let mut f = fs::File::open(src)?;
    std::io::copy(&mut f, &mut zip)?;
    zip.finish()?;
    Ok(())
}

pub fn backup(
    launcher: Launcher,
    game: &str,
    encrypt: bool,
    keep_plaintext: bool,
) -> Result<PathBuf> {
    let games = find_games(launcher)?;
    let target = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .with_context(|| format!("Game '{}' not found for {}", game, launcher))?;

    let backup_dir = get_backup_dir(launcher, &target.name)?;
    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let zip_file = backup_dir.join(format!("{}.zip", timestamp));

    println!("Backing up {}...", target.name);

    if target.save_path.is_file() {
        backup_single_file(&target.save_path, &zip_file)?;
    } else {
        zip_dir(&target.save_path, &zip_file)?;
    }

    if !encrypt {
        println!("Created: {}", zip_file.display());
        return Ok(zip_file);
    }

    println!("Encrypting backup...");
    let pass = crypto::get_password_confirm().context("Failed to get encryption password")?;
    let enc_path = zip_file.with_extension("zip.enc");

    crypto::encrypt_file(&zip_file, &enc_path, &pass)?;

    if !keep_plaintext {
        fs::remove_file(&zip_file)
            .with_context(|| format!("Failed to remove plaintext: {}", zip_file.display()))?;
        println!("Removed plaintext archive");
    }

    println!("Created: {}", enc_path.display());
    Ok(enc_path)
}

pub fn restore(
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
    force_decrypt: bool,
) -> Result<()> {
    let games = find_games(launcher)?;
    let target = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .with_context(|| format!("Game '{}' not found for {}", game, launcher))?;

    let backup_dir = get_backup_dir(launcher, &target.name)?;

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
            .context("No backups found")?,
    };

    let is_encrypted = backup_file.extension().map(|e| e == "enc").unwrap_or(false);

    let (zip_path, _temp): (PathBuf, Option<tempfile::NamedTempFile>) =
        if is_encrypted || force_decrypt {
            if is_encrypted {
                println!("Decrypting archive...");
            }
            let pass = crypto::get_password().context("Failed to get decryption password")?;
            let temp = tempfile::NamedTempFile::with_suffix(".zip")?;
            let temp_path = temp.path().to_path_buf();
            crypto::decrypt_file(&backup_file, &temp_path, &pass)
                .context("Decryption failed - wrong password or corrupted file")?;
            (temp_path, Some(temp))
        } else {
            (backup_file.clone(), None)
        };

    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let safety_path = backup_dir.join(format!("auto_pre_restore_{}.zip", timestamp));

    if target.save_path.exists() {
        println!("Creating safety backup...");
        if target.save_path.is_file() {
            backup_single_file(&target.save_path, &safety_path)?;
        } else {
            zip_dir(&target.save_path, &safety_path)?;
        }
    }

    let is_file_backup = target.save_path.extension().is_some()
        || target.save_path.to_string_lossy().ends_with(".raw");

    let parent_dir = target
        .save_path
        .parent()
        .context("Invalid save path: no parent directory")?;

    if !parent_dir.exists() {
        println!("Creating parent directory: {}", parent_dir.display());
        fs::create_dir_all(parent_dir)
            .with_context(|| format!("Failed to create directory: {}", parent_dir.display()))?;
    }

    if is_file_backup {
        println!(
            "Restoring memory card/file to {}...",
            target.save_path.display()
        );
        if target.save_path.exists() {
            fs::remove_file(&target.save_path)?;
        }
        unzip_file(&zip_path, parent_dir)?;
    } else {
        println!("Restoring directory to {}...", target.save_path.display());
        if target.save_path.exists() {
            clear_dir(&target.save_path)?;
        } else {
            fs::create_dir_all(&target.save_path)?;
        }
        unzip_file(&zip_path, &target.save_path)?;
    }

    println!(
        "Restore complete: {} -> {}",
        backup_file.display(),
        target.save_path.display()
    );
    Ok(())
}
