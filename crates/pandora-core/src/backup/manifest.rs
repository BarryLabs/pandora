//! What Pandora records about a backup, inside the archive itself.
//!
//! The manifest is a small JSON file in the archive. It says which game the
//! backup belongs to, where its saves were, and what went into the archive.
//!
//! It is inside the archive on purpose: a locked backup keeps the manifest
//! locked too, so the names of the save files stay secret.
//!
//! A backup made before the manifest existed still works. It simply has no
//! manifest, and Pandora falls back to finding the game the usual way.

use crate::Game;
use crate::cli::Launcher;
use crate::config::Config;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// The name of the file inside an archive that holds the manifest.
pub const MANIFEST_NAME: &str = "pandora.json";

/// The version of the manifest format.
pub const VERSION: u32 = 1;

/// What Pandora knew about a backup when it made it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    /// The version of this format.
    pub version: u32,
    /// The launcher the backup belongs to.
    pub launcher: String,
    /// The name of the game.
    pub game: String,
    /// The game's ID, for launchers that use one.
    pub game_id: Option<String>,
    /// Where the saves were, on the machine that made the backup. Kept for
    /// reference and for old manifests; restores prefer [`Manifest::location`].
    pub save_path: PathBuf,
    /// Where the saves were, as an anchor and a path beneath it, so they can
    /// be put back on a machine with a different username or layout. Absent
    /// in manifests written before this was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<super::location::Location>,
    /// When the backup was made.
    pub created: String,
    /// The files that belong to the game, when it shares a folder with others.
    pub game_files: Option<Vec<String>>,
    /// The version of Pandora that made the backup.
    pub pandora_version: String,
}

impl Manifest {
    /// A manifest for a game that is about to be backed up.
    pub fn new(launcher: Launcher, game: &Game) -> Self {
        Self {
            version: VERSION,
            launcher: launcher.to_string(),
            game: game.name.clone(),
            game_id: launcher.raw_id_from_name(&game.name).map(str::to_string),
            save_path: game.save_path.clone(),
            location: super::location::Location::describe(&game.save_path),
            created: chrono::Utc::now().to_rfc3339(),
            game_files: game.files.clone(),
            pandora_version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    /// True when the manifest is one this build understands.
    #[must_use]
    pub const fn is_known_version(&self) -> bool {
        self.version == VERSION
    }

    /// The files that belong to the game, if the manifest says.
    #[must_use]
    pub fn files_for_game(&self) -> Option<&[String]> {
        self.game_files.as_deref()
    }
}

/// The time a file was last changed, in seconds since the epoch.
#[must_use]
pub fn modified_seconds(time: std::time::SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_secs()).unwrap_or(i64::MAX),
        Err(e) => -i64::try_from(e.duration().as_secs()).unwrap_or(i64::MAX),
    }
}

/// Read the manifest from an archive.
///
/// Returns `None` when the archive has no manifest, which is the case for
/// backups made by older versions of Pandora.
pub fn read(archive: &Path) -> Result<Option<Manifest>> {
    let file = fs::File::open(archive)
        .with_context(|| format!("Failed to open backup: {}...", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file)?;

    let Ok(entry) = zip.by_name(MANIFEST_NAME) else {
        return Ok(None);
    };

    if entry.size() > 1024 * 1024 {
        bail!("Backup manifest exceeds the 1 MiB limit...");
    }
    let mut text = String::new();
    entry.take(1024 * 1024 + 1).read_to_string(&mut text)?;
    if text.len() > 1024 * 1024 {
        bail!("Backup manifest exceeds the 1 MiB limit...");
    }

    let manifest: Manifest = serde_json::from_str(&text)
        .with_context(|| format!("Failed to read the manifest of {}...", archive.display()))?;
    if !manifest.is_known_version() {
        bail!(
            "Unsupported manifest version {} in {}; this build understands version {}",
            manifest.version,
            archive.display(),
            VERSION
        );
    }

    Ok(Some(manifest))
}

/// Read the manifest from an archive, unlocking it first when needed.
///
/// A locked archive without a password has no manifest to show, so `None` is
/// returned rather than asking for a password here.
pub fn read_with_password(
    config: &Config,
    archive: &Path,
    password: Option<&str>,
) -> Result<Option<Manifest>> {
    if !super::is_encrypted_path(archive) {
        return read(archive);
    }

    let Some(pass) = password else {
        return Ok(None);
    };

    let temp = tempfile::tempdir()?;
    let path = temp.path().join("backup.zip");
    super::crypto::decrypt_file(archive, &path, pass, &config.encryption)
        .context("Decryption failed - wrong password or corrupted file...")?;

    read(&path)
}
