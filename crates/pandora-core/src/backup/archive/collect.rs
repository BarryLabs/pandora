//! Choosing which files go into an archive.

use super::{BackupSettings, Context, Entry, Path, Result, WalkDir, fs, should_exclude};

/// The folders and files of a directory, ready to be put in an archive.
pub(super) fn collect(src: &Path, settings: &BackupSettings) -> Result<(Vec<String>, Vec<Entry>)> {
    let mut folders = Vec::new();
    let mut files = Vec::new();
    let mut skipped_symlinks = Vec::new();

    // Resolve the root once. A user may keep their save directory behind a
    // symlink, and that root is explicitly trusted.
    let canonical_root = src.canonicalize().with_context(|| {
        format!(
            "Failed to resolve backup source directory {}...",
            src.display()
        )
    })?;

    // Excluding a folder also excludes everything inside it. Symlinks are
    // followed only when their target remains inside the backup root.
    let walker = WalkDir::new(&canonical_root)
        .follow_links(true)
        .into_iter()
        .filter_entry(|entry| {
            if entry.depth() == 0 {
                return true;
            }
            let relative = entry
                .path()
                .strip_prefix(&canonical_root)
                .unwrap_or_else(|_| entry.path());
            if should_exclude(relative, &settings.exclude_patterns) {
                return false;
            }

            if fs::symlink_metadata(entry.path())
                .is_ok_and(|metadata| metadata.file_type().is_symlink())
            {
                let Ok(target) = entry.path().canonicalize() else {
                    skipped_symlinks.push(relative.to_string_lossy().into_owned());
                    return false;
                };
                if !target.starts_with(&canonical_root) {
                    skipped_symlinks.push(relative.to_string_lossy().into_owned());
                    return false;
                }
            }

            true
        });

    for entry in walker {
        let entry = entry?;
        let path = entry.path();

        let relative = path.strip_prefix(&canonical_root)?;
        let name = relative.to_string_lossy().replace('\\', "/");

        let metadata = fs::symlink_metadata(path)?;
        if metadata.file_type().is_symlink() {
            let target = path.canonicalize()?;
            if !target.starts_with(&canonical_root) {
                continue;
            }
            if target.is_file() {
                files.push((name, path.to_path_buf()));
            } else if target.is_dir() && !name.is_empty() {
                folders.push(name);
            }
        } else if metadata.is_file() {
            files.push((name, path.to_path_buf()));
        } else if metadata.is_dir() && !name.is_empty() {
            folders.push(name);
        }
    }

    for skipped in &skipped_symlinks {
        eprintln!(
            "Warning: symlinked save path '{skipped}' points outside the backup folder and was not included."
        );
    }

    Ok((folders, files))
}
