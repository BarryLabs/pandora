//! Looking after backups: deleting, pruning, moving them, and the trash.

use super::restore::find_backup;
use super::{
    Config, Context, Launcher, Path, PathBuf, Result, archive, backup_dirs, bail,
    canonicalize_with_missing_leaf, find_game, fs, get_backup_dir, is_plain_name, list_backups,
    resolve_backup_path, sanitize, sidecar_path,
};

/// Delete a single backup archive and its sidecar checksum.
///
/// The game is looked up first, so a backup can be deleted by its ID or by
/// its name.
pub fn delete(config: &Config, launcher: Launcher, game_name: &str, backup_id: &str) -> Result<()> {
    if !is_plain_name(backup_id) {
        bail!("Not a valid backup id: {backup_id}...");
    }

    let folder =
        find_game(config, launcher, game_name).map_or_else(|_| game_name.to_string(), |g| g.name);

    delete_backup(&backup_dirs(config, launcher, &folder), backup_id)
}

/// Delete one backup from the folders, together with its checksum file.
fn delete_backup(backup_dirs: &[PathBuf], backup_id: &str) -> Result<()> {
    let mut removed = false;

    for backup_dir in backup_dirs {
        let Some(backup_path) = resolve_backup_path(backup_dir, backup_id) else {
            continue;
        };

        for path in [backup_path, backup_dir.join(format!("{backup_id}.zip"))] {
            if !path.exists() {
                continue;
            }

            if path.is_dir() {
                fs::remove_dir_all(&path)?;
            } else {
                fs::remove_file(&path)?;
            }

            let sidecar = sidecar_path(&path);
            if sidecar.exists() {
                fs::remove_file(&sidecar)?;
            }

            removed = true;
        }
    }

    if !removed {
        bail!("Backup not found: {backup_id}...");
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
            delete_backup(&backup_dirs(config, launcher, game), &entry.id)?;
        }
    }

    Ok(removed)
}

/// Pack every backup into one archive, so it can be moved to another machine.
///
/// The safety copies made before a restore are left out. They are only there
/// for the machine that made them.
pub fn export(config: &Config, dst: &Path) -> Result<PathBuf> {
    let base = backup_root(config);

    if let Some(parent) = dst.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let file = crate::file::create_private_file(dst)?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();

    if base.is_dir() {
        for entry in walkdir::WalkDir::new(&base)
            .into_iter()
            .filter_map(std::result::Result::ok)
        {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            let Ok(relative) = path.strip_prefix(&base) else {
                continue;
            };
            let name = relative.to_string_lossy().replace('\\', "/");

            if name.contains("auto_") {
                continue;
            }

            zip.start_file(name, options)?;
            let mut f = fs::File::open(path)?;
            std::io::copy(&mut f, &mut zip)?;
        }
    }

    zip.finish()?;

    Ok(dst.to_path_buf())
}

/// The largest backup pack [`import`] accepts, and the most it may expand to.
const MAX_PACK_SIZE: u64 = 8 * 1024 * 1024 * 1024;
const MAX_PACK_TOTAL: u64 = 16 * 1024 * 1024 * 1024;

/// Unpack an archive made by [`export`] into the backup folder.
///
/// Files that are already there are left alone, so nothing is lost.
///
/// The pack is read as untrusted input: it is size-limited, must hold only
/// regular files beneath the backup folder, and is copied with the same
/// private permissions as a fresh backup. Only use it for local packs.
pub fn import(config: &Config, src: &Path) -> Result<usize> {
    let configured_base = backup_root(config);
    let base = canonicalize_with_missing_leaf(&configured_base).ok_or_else(|| {
        anyhow::anyhow!(
            "Failed to resolve backup folder {}...",
            configured_base.display()
        )
    })?;
    crate::file::create_private_dir(&base)?;

    let size = fs::metadata(src)?.len();
    if size > MAX_PACK_SIZE {
        bail!("Backup pack is larger than the {MAX_PACK_SIZE} byte limit...");
    }

    let mut zip = zip::ZipArchive::new(fs::File::open(src)?)?;
    if zip.len() > archive::MAX_ARCHIVE_ENTRIES {
        bail!("Backup pack has too many entries...");
    }

    let mut count = 0usize;
    let mut total = 0u64;

    for index in 0..zip.len() {
        let mut member = zip.by_index(index)?;
        let name = member.name()?.to_string();
        let Some(relative) = member.enclosed_name() else {
            bail!("Backup pack contains an unsafe path: {name}...");
        };
        if member.is_dir() {
            continue;
        }
        if member.is_symlink() {
            bail!("Backup pack contains a symbolic link: {name}...");
        }

        let target = base.join(&relative);
        if target.exists() {
            continue;
        }

        // An existing directory in the backup folder must not be a symlink
        // that redirects an import outside the configured backup root.
        let resolved_target = canonicalize_with_missing_leaf(&target).ok_or_else(|| {
            anyhow::anyhow!(
                "Failed to resolve import destination {}...",
                target.display()
            )
        })?;
        if !resolved_target.starts_with(&base) {
            bail!(
                "Import destination {} leaves the backup folder and was refused...",
                target.display()
            );
        }

        if let Some(parent) = target.parent() {
            crate::file::create_private_dir(parent)?;
        }
        let mut file = crate::file::create_private_file(&target)?;
        let budget = MAX_PACK_TOTAL.saturating_sub(total);
        let copied = archive::copy_limited(&mut member, &mut file, budget)
            .with_context(|| format!("Backup pack member '{name}' is too large..."))?;
        total = total.saturating_add(copied);
        count += 1;
    }

    Ok(count)
}

/// Move a backup to the trash, so it can be put back.
///
/// The trash lives inside the backup folder, so it moves with it.
pub fn trash_backup(
    config: &Config,
    launcher: Launcher,
    game: &str,
    backup_id: &str,
) -> Result<PathBuf> {
    if !is_plain_name(backup_id) {
        bail!("Not a valid backup id: {backup_id}...");
    }

    let dirs = backup_dirs(config, launcher, game);
    let Some(archive) = find_backup(&dirs, backup_id) else {
        bail!("Backup not found: {backup_id}...");
    };

    let trash = trash_dir(config)
        .join(launcher.to_string())
        .join(sanitize(game));
    fs::create_dir_all(&trash)?;

    let name = archive
        .file_name()
        .context("Invalid backup name...")?
        .to_string_lossy()
        .to_string();

    let target = trash.join(&name);
    crate::file::replace_file(&archive, &target)
        .with_context(|| format!("Failed to move {} to the trash...", archive.display()))?;

    let sidecar = sidecar_path(&archive);
    if sidecar.exists() {
        let _ = fs::rename(&sidecar, sidecar_path(&target));
    }

    Ok(target)
}

/// Put a trashed backup back.
pub fn untrash_backup(
    config: &Config,
    launcher: Launcher,
    game: &str,
    file_name: &str,
) -> Result<PathBuf> {
    if !is_plain_name(file_name) {
        bail!("Not a valid backup name: {file_name}...");
    }

    let trash = trash_dir(config)
        .join(launcher.to_string())
        .join(sanitize(game));
    let from = trash.join(file_name);
    if !from.exists() {
        bail!("The trashed backup is gone...");
    }

    let dir = get_backup_dir(config, launcher, game)?;
    let to = dir.join(file_name);
    crate::file::replace_file(&from, &to)
        .with_context(|| format!("Failed to put {} back...", from.display()))?;

    let sidecar = sidecar_path(&from);
    if sidecar.exists() {
        let _ = fs::rename(&sidecar, sidecar_path(&to));
    }

    Ok(to)
}

/// The folder deleted backups are kept in.
fn trash_dir(config: &Config) -> PathBuf {
    backup_root(config).join(".trash")
}

/// The folder every backup lives in.
pub(super) fn backup_root(config: &Config) -> PathBuf {
    crate::config::env_path(&["PANDORA_BACKUP_PATH", "PANDORA_BACKUP_DIR"])
        .or_else(|| config.paths.backup_dir.clone())
        .unwrap_or_else(|| {
            dirs::data_local_dir()
                .map_or_else(|| PathBuf::from("backups"), |d| d.join("pandora/backups"))
        })
}
