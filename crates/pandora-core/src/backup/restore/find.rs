//! Finding the archive to restore, and the safety copies taken before a restore.

use super::{
    Config, Local, Path, PathBuf, Result, UNIX_EPOCH, backup_single_file, entry_count, fs,
    is_backup_archive_name, is_internal_name, resolve_backup_path, unique_archive_path,
    zip_dir_with_settings,
};

/// Find the most recent backup archive in any of the folders.
pub(super) fn latest_backup_path(backup_dirs: &[PathBuf]) -> Option<PathBuf> {
    backup_dirs
        .iter()
        .filter_map(|dir| {
            fs::read_dir(dir)
                .ok()?
                .filter_map(std::result::Result::ok)
                .filter(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    is_backup_archive_name(&name) && !is_internal_name(&name)
                })
                .max_by_key(|e| {
                    e.metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(UNIX_EPOCH)
                })
                .map(|e| e.path())
        })
        .max_by_key(|path| {
            path.metadata()
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH)
        })
}

/// Copy the current save data next to the backups, so it can be recovered if
/// a restore goes wrong.
pub(super) fn write_safety_backup(config: &Config, target: &Path, backup_dir: &Path) -> Result<()> {
    if !config.backup.pre_restore_backup || !target.exists() {
        return Ok(());
    }

    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let mut safety_path =
        unique_archive_path(backup_dir, &format!("auto_pre_restore_{timestamp}"), ".zip")?;

    if target.is_file() {
        backup_single_file(target, safety_path.path(), config.backup.compression_level)?;
    } else {
        zip_dir_with_settings(target, safety_path.path(), &config.backup)?;
    }
    safety_path.commit();

    Ok(())
}

pub(super) fn is_file_restore(zip_path: &Path, target: &Path) -> Result<bool> {
    if target.exists() {
        return Ok(target.is_file());
    }

    let file = fs::File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    // The manifest does not count as a save file.
    if entry_count(&archive) != 1 {
        return Ok(false);
    }
    let entry = archive.by_index(0)?;
    Ok(entry.is_file())
}

/// Locate an existing backup by id in any of the folders.
pub(in crate::backup) fn find_backup(backup_dirs: &[PathBuf], backup_id: &str) -> Option<PathBuf> {
    backup_dirs
        .iter()
        .find_map(|dir| resolve_backup_path(dir, backup_id))
}

/// Pick the archive a restore should use: the one that was asked for, or the
/// most recent one.
pub(in crate::backup) fn pick_archive(
    backup_dirs: &[PathBuf],
    backup_id: Option<&str>,
) -> Result<PathBuf> {
    backup_id.map_or_else(
        || {
            latest_backup_path(backup_dirs).ok_or_else(|| {
                anyhow::Error::new(crate::error::NotFound("No backups found...".to_string()))
            })
        },
        |id| {
            find_backup(backup_dirs, id).ok_or_else(|| {
                let where_ = backup_dirs
                    .first()
                    .map_or_else(String::new, |dir| dir.display().to_string());
                anyhow::Error::new(crate::error::NotFound(format!(
                    "Backup '{id}' not found in {where_}..."
                )))
            })
        },
    )
}
