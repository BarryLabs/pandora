use crate::cli::Launcher;
use crate::launchers::{citra, dolphin, pcsx2, steam, torzu, yuzu};
use crate::models::Game;
use crate::utils::{clear_dir, sanitize, unzip_file, zip_dir};
use anyhow::{Context, Result, bail};
use chrono::Local;
use dirs;
use std::fs;
use std::path::{Path, PathBuf};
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

fn find_games(launcher: Launcher) -> Result<Vec<Game>> {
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

pub fn backup(launcher: Launcher, game: &str) -> Result<()> {
    let games = find_games(launcher)?;

    let target = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .with_context(|| format!("Game '{}' not found for {}", game, launcher))?;

    let backup_dir = get_backup_dir(launcher, &target.name)?;
    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let backup_file = backup_dir.join(format!("{}.zip", timestamp));

    println!("Backing up {}...", target.name);

    if target.save_path.is_file() {
        backup_single_file(&target.save_path, &backup_file)?;
    } else {
        zip_dir(&target.save_path, &backup_file)?;
    }

    println!("Created: {}", backup_file.display());
    Ok(())
}

pub fn restore(launcher: Launcher, game: &str, backup_id: Option<&str>) -> Result<()> {
    let games = find_games(launcher)?;
    let target = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case(game))
        .with_context(|| format!("Game '{}' not found", game))?;

    let backup_dir = get_backup_dir(launcher, &target.name)?;

    let backup_file = if let Some(id) = backup_id {
        backup_dir.join(format!("{}.zip", id))
    } else {
        fs::read_dir(&backup_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .map(|ext| ext == "zip")
                    .unwrap_or(false)
            })
            .filter(|e| {
                !e.file_name()
                    .to_string_lossy()
                    .starts_with("auto_pre_restore")
            })
            .max_by_key(|e| {
                e.metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .unwrap_or(std::time::UNIX_EPOCH)
            })
            .map(|e| e.path())
            .context("No backups found")?
    };

    if !backup_file.exists() {
        bail!("Backup file not found: {}", backup_file.display());
    }

    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let safety_path = backup_dir.join(format!("auto_pre_restore_{}.zip", timestamp));
    println!("Creating safety backup of current saves...");

    if target.save_path.is_file() {
        backup_single_file(&target.save_path, &safety_path)?;

        println!("Restoring file from {}...", backup_file.display());
        fs::remove_file(&target.save_path)?;
        let parent = target.save_path.parent().context("No parent directory")?;
        unzip_file(&backup_file, parent)?;
    } else {
        zip_dir(&target.save_path, &safety_path)?;

        println!("Restoring directory from {}...", backup_file.display());
        clear_dir(&target.save_path)?;
        unzip_file(&backup_file, &target.save_path)?;
    }

    println!("Restore complete");
    Ok(())
}
