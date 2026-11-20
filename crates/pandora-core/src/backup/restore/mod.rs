//! Restoring saves: putting archives back, with the safety rules that go with it.
//!
//! The public entry points are here. Writing the files is in `apply`, the lock
//! that keeps two restores apart is in `lock`, and finding archives is in `find`.

use super::{
    ChecksumStatus, Config, Context, Game, Launcher, Local, Path, PathBuf, Result, UNIX_EPOCH,
    Zeroizing, backup_dirs, backup_single_file, bail, checksum_status, crypto, entry_count,
    find_game, fs, get_backup_dir, is_backup_archive_name, is_encrypted_path, is_internal_name,
    is_within_home, location, manifest, resolve_backup_path, stage_files, unique_archive_path,
    unzip_file, zip_dir_with_settings,
};

mod apply;
mod find;
mod lock;

pub(in crate::backup) use apply::manifest_destination;
use apply::{
    prepare_archive, restore_selected_files, restore_target, single_file_in, staged_file_name,
};
pub(in crate::backup) use find::{find_backup, pick_archive};
use find::{is_file_restore, write_safety_backup};
use lock::Lockfile;

/// What a restore did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestoreReport {
    /// How the archive was checked before it was applied.
    pub checksum: ChecksumStatus,
}

impl RestoreReport {
    /// True when the archive matched its checksum. A restore without a
    /// checksum still happens, but it was not verified.
    #[must_use]
    pub const fn is_verified(&self) -> bool {
        matches!(self.checksum, ChecksumStatus::Valid)
    }

    /// A line for the user when the restore was not verified, or `None` when
    /// it was. Every interface uses this, so the warning reads the same
    /// everywhere.
    #[must_use]
    pub const fn unverified_warning(&self) -> Option<&'static str> {
        match self.checksum {
            ChecksumStatus::Valid => None,
            ChecksumStatus::Missing => {
                Some("This backup has no checksum, so its contents could not be verified.")
            }
            ChecksumStatus::Mismatch => Some("This backup failed its checksum. It may be damaged."),
        }
    }
}

/// Restore a game's saves from a backup. Without a `backup_id`, the most
/// recent backup is used.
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

/// Like [`restore`], but also reports how the archive was checked.
pub fn restore_with_report(
    config: &Config,
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
    decrypt: bool,
    password: Option<&str>,
) -> Result<RestoreReport> {
    restore_to(config, launcher, game, backup_id, decrypt, password, None)
}

/// Restore a game's saves, into a folder of your choosing.
///
/// The game does not have to be installed. When it is not, the manifest inside
/// the backup says where the saves were, so a backup can be put back on a new
/// machine.
pub fn restore_to(
    config: &Config,
    launcher: Launcher,
    game: &str,
    backup_id: Option<&str>,
    decrypt: bool,
    password: Option<&str>,
    target: Option<&Path>,
) -> Result<RestoreReport> {
    // The game may not be installed. The manifest inside the backup knows
    // where the saves were.
    let found = find_game(config, launcher, game).ok();
    let name = found
        .as_ref()
        .map_or_else(|| game.to_string(), |g| g.name.clone());

    // The game's own name is used, so a backup made by ID and a restore made
    // by name still meet in the same folder.
    let backup_dirs = backup_dirs(config, launcher, &name);
    let backup_dir = get_backup_dir(config, launcher, &name)?;

    let backup_file = pick_archive(&backup_dirs, backup_id)?;

    let prepared = prepare_archive(config, &backup_file, decrypt, password)?;

    let zip_path = prepared.zip.clone();
    let checksum = prepared.checksum;

    // The manifest says what went into the archive, and where the saves were.
    let manifest = manifest::read(&zip_path)
        .context("Failed to read the manifest from the backup archive...")?;

    // When the caller gives a folder, the saves go inside it, even when the
    // save is a single file.
    let into_folder = target.is_some();

    let target = restore_target(found.as_ref(), manifest.as_ref(), target)?;

    // Some launchers keep several games in one folder. Only the files of this
    // game are restored then.
    let game_files = found.as_ref().and_then(|g| g.files.clone()).or_else(|| {
        manifest
            .as_ref()
            .and_then(|m| m.files_for_game().map(<[String]>::to_vec))
    });

    // Append rather than replace the extension, so two games never share a
    // lock file.
    let mut lock_name = target.as_os_str().to_owned();
    lock_name.push(".pandora_restore_lock");
    let lock_path = PathBuf::from(lock_name);
    // The save folder may not exist yet, for instance on a fresh install.
    if let Some(parent) = lock_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Could not create {}...", parent.display()))?;
    }
    let _lock = Lockfile::new(&lock_path)
        .with_context(|| format!("Could not create restore lock: {}...", lock_path.display()))?;

    if game_files.is_some() {
        restore_selected_files(
            config,
            &target,
            &zip_path,
            &backup_dir,
            game_files.as_deref(),
        )?;
        return Ok(RestoreReport { checksum });
    }

    write_safety_backup(config, &target, &backup_dir)?;

    let is_file_backup = is_file_restore(&zip_path, &target)?;

    // Where the saves end up. A single file goes inside the folder the caller
    // asked for.
    let destination = if into_folder && is_file_backup {
        let name = staged_file_name(&zip_path)?;
        fs::create_dir_all(&target)
            .with_context(|| format!("Failed to create directory: {}...", target.display()))?;
        target.join(name)
    } else {
        target
    };

    let parent_dir = destination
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
    let had_existing = destination.exists();
    let old = staging.path().join("old");
    if had_existing {
        fs::rename(&destination, &old).with_context(|| {
            format!(
                "Failed to move current saves aside: {}...",
                destination.display()
            )
        })?;
    }

    if let Err(e) = fs::rename(&staged, &destination) {
        if had_existing && let Err(rollback) = fs::rename(&old, &destination) {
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
                destination.display()
            )
        });
    }

    Ok(RestoreReport { checksum })
}
