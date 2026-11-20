//! Create, restore, list, and prune encrypted or plaintext save archives.

use self::archive::{
    backup_single_file, backup_single_file_with_manifest, unzip_file, zip_dir_with_manifest,
    zip_dir_with_settings,
};
pub mod archive;
pub mod crypto;
pub mod integrity;
pub mod location;
pub mod manifest;
pub mod status;

mod home;
mod listing;
mod maintenance;
mod restore;
mod verify;

pub use home::*;
pub use listing::*;
pub use maintenance::*;
pub use restore::*;
pub use verify::*;

use self::integrity::{ChecksumStatus, checksum_status, sidecar_path, write_checksum};
use crate::Game;
use crate::cli::Launcher;
use crate::config::Config;
use anyhow::{Context, Result, bail};
use chrono::Local;
use clap::ValueEnum;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use zeroize::Zeroizing;

/// Replace characters that are illegal in file names with an underscore.
fn sanitize(name: &str) -> String {
    crate::file::safe_name(name)
}

/// Find a game by name, or by its raw ID.
pub fn find_game(config: &Config, launcher: Launcher, game: &str) -> Result<Game> {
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
        .ok_or_else(|| {
            anyhow::Error::new(crate::error::NotFound(format!(
                "Game '{game}' not found for {launcher}. Pandora can only work with games it can find..."
            )))
        })
}

/// A free file name for a backup with this id.
///
/// Timestamps only have a second of resolution, so two backups made in the
/// same second would otherwise overwrite each other. The number keeps both.
struct ReservedArchive {
    path: PathBuf,
    committed: bool,
}

impl ReservedArchive {
    const fn new(path: PathBuf) -> Self {
        Self {
            path,
            committed: false,
        }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    const fn commit(&mut self) {
        self.committed = true;
    }
}

impl Drop for ReservedArchive {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn unique_archive_path(dir: &Path, id: &str, suffix: &str) -> Result<ReservedArchive> {
    let mut number = 0u32;

    loop {
        let name = if number == 0 {
            format!("{id}{suffix}")
        } else {
            format!("{id}_{number}{suffix}")
        };

        let path = dir.join(name);
        match crate::file::create_private_file_new(&path) {
            Ok(file) => {
                drop(file);
                return Ok(ReservedArchive::new(path));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                number += 1;
            }
            Err(e) => {
                return Err(e).with_context(|| {
                    format!("Failed to reserve backup file {}...", path.display())
                });
            }
        }
    }
}

/// Copy some files out of a folder, so they can be archived on their own.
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

/// Where the backups of a game are kept.
///
/// Honors `PANDORA_BACKUP_PATH`, then `config.paths.backup_dir`, then the
/// platform data directory. Nothing is written to disk.
#[must_use]
pub fn backup_dir_path(config: &Config, launcher: Launcher, game: &str) -> PathBuf {
    backup_dirs(config, launcher, game)
        .into_iter()
        .next()
        .unwrap_or_default()
}

/// The folders a game's backups can be in.
///
/// The first one is where new backups go. Launchers that work with IDs file
/// them under the ID, so the folder stays the same when a game is given a
/// nicer name, and so a game can still be found when it is not installed.
///
/// The second one is where the backups were kept before, so an update never
/// hides anything that is already there.
fn backup_dirs(config: &Config, launcher: Launcher, game: &str) -> Vec<PathBuf> {
    let dir = backup_root(config).join(launcher.to_string());
    let by_id = dir.join(sanitize(&backup_key(launcher, game)));
    let by_name = dir.join(sanitize(game));

    if by_id == by_name {
        vec![by_name]
    } else {
        vec![by_id, by_name]
    }
}

/// The name a game's backups are filed under.
///
/// Launchers that work with IDs file them under the ID, so the folder stays
/// the same when a game is given a nicer name, and so a game can still be
/// found when it is not installed. Every other launcher uses the game's name.
fn backup_key(launcher: Launcher, game: &str) -> String {
    launcher.raw_id_from_name(game).unwrap_or(game).to_string()
}

/// Where the backups of a game are kept. The folder is created if needed.
pub fn get_backup_dir(config: &Config, launcher: Launcher, game: &str) -> Result<PathBuf> {
    let path = backup_dir_path(config, launcher, game);
    // Every folder the backups go through is made private, from the top
    // folder down to the game's own folder.
    let root = config.paths.backup_dir.clone();
    let mut made = PathBuf::new();
    for part in path.components() {
        made.push(part);
        if root.as_ref().is_some_and(|r| made.starts_with(r)) || made == path {
            crate::file::create_private_dir(&made)?;
        } else {
            fs::create_dir_all(&made)?;
        }
    }
    Ok(path)
}

/// Create a zip archive of a game's save data.
///
/// With `encrypt`, the archive is locked with a password and the plaintext
/// copy is removed unless `keep_plaintext` is set.
pub fn backup(
    config: &Config,
    launcher: Launcher,
    game: &str,
    output: Option<&Path>,
    encrypt: bool,
    keep_plaintext: bool,
    password: Option<&str>,
) -> Result<PathBuf> {
    let entry = find_game(config, launcher, game)?;
    backup_entry(
        config,
        launcher,
        &entry,
        output,
        encrypt,
        keep_plaintext,
        password,
    )
}

/// Back up a game that has already been found.
///
/// The game's own name is used for the backup folder, so a game is always
/// backed up and restored from the same place.
pub fn backup_entry(
    config: &Config,
    launcher: Launcher,
    entry: &Game,
    output: Option<&Path>,
    encrypt: bool,
    keep_plaintext: bool,
    password: Option<&str>,
) -> Result<PathBuf> {
    let game = &entry.name;
    let target = entry.save_path.clone();

    if !target.exists() {
        bail!(
            "There is nothing to back up: {} does not exist...",
            target.display()
        );
    }

    let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let (zip_file, mut reservation) = match output {
        Some(output) if output.is_dir() || output.extension().is_none() => {
            fs::create_dir_all(output)?;
            // The game is part of the name, because one folder can hold the
            // backups of many games.
            let id = format!("{}_{timestamp}", sanitize(game));
            let reservation = unique_archive_path(output, &id, ".zip")?;
            (reservation.path().to_path_buf(), reservation)
        }
        Some(output) => {
            let dir = output.parent().context("Invalid output path...")?;
            fs::create_dir_all(dir)?;
            let name = output
                .file_name()
                .context("Invalid output path...")?
                .to_string_lossy()
                .to_string();
            let path = dir.join(name);
            crate::file::create_private_file_new(&path)
                .with_context(|| format!("Failed to reserve backup file {}...", path.display()))?;
            (path.clone(), ReservedArchive::new(path))
        }
        None => {
            let dir = get_backup_dir(config, launcher, game)?;
            let reservation = unique_archive_path(&dir, &timestamp, ".zip")?;
            (reservation.path().to_path_buf(), reservation)
        }
    };

    let manifest = manifest::Manifest::new(launcher, entry);

    // Work out the password before any archive exists, so a cancelled prompt
    // leaves nothing behind.
    let pass = if encrypt {
        Some(match password {
            Some(p) => Zeroizing::new(p.to_string()),
            None => {
                crypto::get_password_confirm().context("Failed to get encryption password...")?
            }
        })
    } else {
        None
    };

    // The folder that is actually archived. A staged folder holds only the
    // files of this game, when several games share one folder.
    let staged;
    let source: &Path = match &entry.files {
        Some(files) => {
            staged = stage_files(&target, files)?;
            staged.path()
        }
        None => &target,
    };

    // Encrypted, and no plaintext wanted: the zip is encrypted as it is made,
    // so the saves never sit on disk unlocked.
    if let (Some(pass), false) = (&pass, keep_plaintext) {
        let enc_path = zip_file.with_extension("zip.enc");
        archive::backup_encrypted(
            source,
            &enc_path,
            pass,
            &config.encryption,
            &config.backup,
            &manifest,
        )?;
        // The placeholder reserved for the plaintext name is no longer needed.
        drop(reservation);
        let _ = fs::remove_file(&zip_file);
        write_checksum(&enc_path).context("Failed to write the checksum for the backup...")?;
        return Ok(enc_path);
    }

    if source.is_file() {
        backup_single_file_with_manifest(source, &zip_file, &config.backup, &manifest)?;
    } else {
        zip_dir_with_manifest(source, &zip_file, &config.backup, &manifest)?;
    }

    write_checksum(&zip_file).context("Failed to write the checksum for the backup...")?;
    reservation.commit();

    let Some(pass) = pass else {
        return Ok(zip_file);
    };

    // Plaintext was asked for alongside the encrypted copy, so it is encrypted
    // from the finished zip.
    let enc_path = zip_file.with_extension("zip.enc");
    crypto::encrypt_file(&zip_file, &enc_path, &pass, &config.encryption)?;
    write_checksum(&enc_path).context("Failed to write the checksum for the backup...")?;

    if !keep_plaintext {
        fs::remove_file(&zip_file)
            .with_context(|| format!("Failed to remove plaintext: {}...", zip_file.display()))?;
        // The plaintext's checksum would otherwise be left behind.
        let plain_sidecar = sidecar_path(&zip_file);
        if plain_sidecar.exists() {
            fs::remove_file(&plain_sidecar)?;
        }
    }

    Ok(enc_path)
}
