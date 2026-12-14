//! Finding the archive to restore, and the safety copies taken before a restore.

use super::{
    Config, Local, Path, PathBuf, Result, backup_single_file, compare_newest_first, entry_count,
    fs, is_backup_archive_name, is_internal_name, resolve_backup_path, unique_archive_path,
    zip_dir_with_settings,
};

/// Find the most recent backup archive in any of the folders.
///
/// The newest backup is decided by its timestamp name, the same way
/// [`list_backups`](super::super::list_backups) orders them, not by the file's
/// modification time. A backup copied from another machine keeps its name and
/// its place in the order even if the copy has a newer modification time.
pub(super) fn latest_backup_path(backup_dirs: &[PathBuf]) -> Option<PathBuf> {
    let mut found: Vec<(String, bool, PathBuf)> = Vec::new();

    for dir in backup_dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };

        for entry in entries.filter_map(std::result::Result::ok) {
            let name = entry.file_name().to_string_lossy().to_string();
            if is_internal_name(&name) || !is_backup_archive_name(&name) {
                continue;
            }

            let lower = name.to_ascii_lowercase();
            let (id, encrypted) = if lower.ends_with(".zip.enc") {
                (name[..name.len() - ".zip.enc".len()].to_string(), true)
            } else {
                (name[..name.len() - ".zip".len()].to_string(), false)
            };

            match found.iter_mut().find(|(existing, _, _)| *existing == id) {
                Some(slot) if encrypted && !slot.1 => {
                    slot.1 = true;
                    slot.2 = entry.path();
                }
                None => found.push((id, encrypted, entry.path())),
                Some(_) => {}
            }
        }
    }

    found.sort_by(|a, b| compare_newest_first(&a.0, &b.0));
    found.into_iter().next().map(|(_, _, path)| path)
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

#[cfg(test)]
mod tests {
    use super::latest_backup_path;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn the_newest_backup_is_chosen_by_name_not_modification_time() {
        let dir = tempfile::tempdir().unwrap();
        let older = dir.path().join("20260101_120000.zip");
        let newer = dir.path().join("20261201_120000.zip");
        fs::write(&older, b"old").unwrap();
        fs::write(&newer, b"new").unwrap();

        // Give the older backup a much newer modification time, as happens
        // when backups are copied or synced between machines.
        let future = std::time::SystemTime::now() + std::time::Duration::from_hours(24);
        fs::OpenOptions::new()
            .write(true)
            .open(&older)
            .unwrap()
            .set_modified(future)
            .unwrap();

        assert_eq!(
            latest_backup_path(&[PathBuf::from(dir.path())]),
            Some(newer)
        );
    }
}
