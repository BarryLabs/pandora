//! Taking archives apart: extracting them safely, and listing what is inside.

use super::time::entry_time;
use super::{
    Context, MAX_ARCHIVE_ENTRIES, MAX_ENTRY_SIZE, MAX_TOTAL_SIZE, Path, Result, Write, fs,
};

/// Extract a zip archive into a directory.
///
/// The manifest is not written out. It describes the backup, and it does not
/// belong in the save folder.
pub fn unzip_file(src: &Path, dst: &Path) -> Result<()> {
    let file = fs::File::open(src)?;
    let mut archive = zip::ZipArchive::new(file)?;

    fs::create_dir_all(dst)?;

    if archive.len() > MAX_ARCHIVE_ENTRIES {
        anyhow::bail!("Backup archive has too many entries: the limit is {MAX_ARCHIVE_ENTRIES}...");
    }

    let mut total_size = 0u64;
    let mut seen = std::collections::HashSet::new();
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let name = file.name()?.to_string();

        let relative = file
            .enclosed_name()
            .ok_or_else(|| anyhow::anyhow!("Backup archive contains an unsafe path: {name}"))?;

        if relative.to_string_lossy() == super::manifest::MANIFEST_NAME {
            continue;
        }
        // Do not allow ambiguous names or non-regular entries in an archive
        // that will eventually be applied to the user's filesystem.
        if !seen.insert(relative.clone()) {
            anyhow::bail!("Backup archive contains duplicate path: {name}");
        }
        if file.is_symlink() {
            anyhow::bail!("Backup archive contains a symbolic link: {name}");
        }

        let outpath = dst.join(relative);

        if file.is_dir() {
            fs::create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut outfile = fs::File::create(&outpath)?;
            if let Some(mode) = file.unix_mode() {
                let _ = set_mode(&outfile, mode);
            }
            let budget = MAX_TOTAL_SIZE.saturating_sub(total_size);
            let written = copy_limited(&mut file, &mut outfile, MAX_ENTRY_SIZE.min(budget))
                .with_context(|| format!("Backup archive entry '{name}' is too large or expands past the size limit..."))?;
            total_size = total_size.saturating_add(written);

            if let Some(time) = file.last_modified().and_then(entry_time) {
                let _ = outfile.set_times(fs::FileTimes::new().set_modified(time));
            }
        }
    }
    Ok(())
}

/// Give an extracted file the permission bits recorded in the archive.
#[cfg(unix)]
fn set_mode(file: &fs::File, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    file.set_permissions(fs::Permissions::from_mode(mode & 0o777))
}

#[cfg(not(unix))]
fn set_mode(_file: &fs::File, _mode: u32) -> std::io::Result<()> {
    Ok(())
}

/// Copy at most `limit` bytes. Going over the limit is an error, so a
/// decompression bomb stops as soon as it crosses the line.
pub fn copy_limited(
    reader: &mut impl std::io::Read,
    writer: &mut impl Write,
    limit: u64,
) -> Result<u64> {
    let mut limited = std::io::Read::take(&mut *reader, limit.saturating_add(1));
    let copied = std::io::copy(&mut limited, writer)?;
    if copied > limit {
        anyhow::bail!("entry exceeds the {limit} byte limit");
    }
    Ok(copied)
}

/// A file inside an archive.
pub struct ArchiveEntry {
    /// The path inside the archive.
    pub name: String,
    /// The size in bytes.
    pub size: u64,
}

/// The files in an archive, with their sizes.
///
/// The manifest is left out. It is not a save file.
pub fn list_entries(archive: &Path) -> Result<Vec<ArchiveEntry>> {
    let file = fs::File::open(archive)
        .with_context(|| format!("Failed to open backup: {}...", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file)?;

    let mut entries = Vec::new();

    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        let name = entry.name()?;
        if !entry.is_file() || name == super::manifest::MANIFEST_NAME {
            continue;
        }
        entries.push(ArchiveEntry {
            name: name.to_string(),
            size: entry.size(),
        });
    }

    Ok(entries)
}
