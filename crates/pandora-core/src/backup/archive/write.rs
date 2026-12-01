//! Writing zip archives, plain and encrypted, from a folder or a single file.

use super::collect::collect;
use super::time::zip_time;
use super::{
    BackupSettings, Context, FileOptions, Path, PathBuf, Result, SimpleFileOptions, Write, fs,
};

/// Limits applied while extracting an archive. They prevent a small, hostile
/// archive from filling the disk or creating an unbounded number of files.
pub const MAX_ARCHIVE_ENTRIES: usize = 100_000;
pub(super) const MAX_ENTRY_SIZE: u64 = 4 * 1024 * 1024 * 1024;
pub(super) const MAX_TOTAL_SIZE: u64 = 16 * 1024 * 1024 * 1024;

/// The options used for every entry in an archive.
///
/// Level 0 stores the files uncompressed. Other levels use zstd, which is
/// several times faster than deflate for save data at a similar size, and
/// the level is passed straight through (1 to 9). Deflate archives written
/// before this change still restore, because each entry says how it was
/// compressed.
pub(super) fn options_for(compression_level: i64) -> SimpleFileOptions {
    let level = compression_level.clamp(0, 9);

    if level == 0 {
        FileOptions::default().compression_method(zip::CompressionMethod::Stored)
    } else {
        FileOptions::default()
            .compression_method(zip::CompressionMethod::Zstd)
            .compression_level(Some(level))
    }
}

/// Write the entries of a zip archive into any sink.
///
/// The files are added first, then the manifest, so a manifest can say what
/// went into the archive. The sink does not need to seek, so the same code
/// writes a plain archive and a streamed encrypted one.
pub(super) fn write_entries<W: Write>(
    sink: W,
    folders: &[String],
    files: &[Entry],
    settings: &BackupSettings,
    manifest: Option<&super::manifest::Manifest>,
) -> Result<W> {
    let mut zip = zip::ZipWriter::new_stream(sink);
    let options = options_for(settings.compression_level);

    for name in folders {
        zip.add_directory(name, options)?;
    }

    for (name, path) in files {
        let time = fs::metadata(path)
            .and_then(|m| m.modified())
            .map_or_else(|_| zip::DateTime::default_for_write(), zip_time);

        zip.start_file(
            name,
            options
                .last_modified_time(time)
                .unix_permissions(entry_mode(path)),
        )?;
        let mut f = fs::File::open(path)?;
        std::io::copy(&mut f, &mut zip)?;
    }

    if let Some(manifest) = manifest {
        zip.start_file(super::manifest::MANIFEST_NAME, options)?;
        let text = serde_json::to_string_pretty(manifest)?;
        zip.write_all(text.as_bytes())?;
    }

    Ok(zip.finish()?.into_inner())
}

/// The permission bits an entry gets: the file's own mode on Unix, and 0600
/// elsewhere, so an extracted save is never more readable than the backup.
#[cfg(unix)]
fn entry_mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt as _;
    fs::symlink_metadata(path).map_or(0o600, |m| m.permissions().mode() & 0o777)
}

#[cfg(not(unix))]
fn entry_mode(_path: &Path) -> u32 {
    0o600
}

/// The temporary file an archive is written to, in the same folder as `dst`,
/// so the final rename stays on one filesystem.
pub(super) fn temp_in_parent(dst: &Path) -> Result<tempfile::NamedTempFile> {
    let parent = dst
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    tempfile::NamedTempFile::new_in(parent)
        .context("Failed to create a temporary backup archive...")
}

/// Write a plain zip archive to `dst`.
pub(super) fn write_zip(
    dst: &Path,
    folders: &[String],
    files: &[Entry],
    settings: &BackupSettings,
    manifest: Option<&super::manifest::Manifest>,
) -> Result<()> {
    let temp = temp_in_parent(dst)?;
    let file = temp
        .as_file()
        .try_clone()
        .context("Failed to prepare the backup archive...")?;
    let writer = std::io::BufWriter::new(file);
    let writer = write_entries(writer, folders, files, settings, manifest)?;
    let file = writer
        .into_inner()
        .map_err(|e| anyhow::anyhow!("Failed to flush the backup archive: {e}..."))?;
    file.sync_all()
        .context("Failed to sync the backup archive...")?;
    crate::file::replace_file(&temp.into_temp_path(), dst)
        .with_context(|| format!("Failed to create backup archive: {}...", dst.display()))?;
    Ok(())
}

/// Write an encrypted archive to `dst`, without ever writing the plaintext zip
/// to disk. The zip is encrypted as it is produced.
pub fn write_zip_encrypted(
    dst: &Path,
    password: &str,
    encryption: &crate::config::EncryptionSettings,
    folders: &[String],
    files: &[Entry],
    settings: &BackupSettings,
    manifest: Option<&super::manifest::Manifest>,
) -> Result<()> {
    let temp = temp_in_parent(dst)?;
    let file = temp
        .as_file()
        .try_clone()
        .context("Failed to prepare the encrypted archive...")?;
    let out = std::io::BufWriter::new(file);
    let encryptor = super::crypto::StreamEncryptor::new(out, password, encryption)?;
    let encryptor = write_entries(encryptor, folders, files, settings, manifest)?;
    let out = encryptor.finish()?;
    let file = out
        .into_inner()
        .map_err(|e| anyhow::anyhow!("Failed to flush the encrypted archive: {e}..."))?;
    file.sync_all()
        .context("Failed to sync the encrypted archive...")?;
    crate::file::replace_file(&temp.into_temp_path(), dst)
        .with_context(|| format!("Failed to create encrypted file: {}...", dst.display()))?;
    crate::file::restrict(dst)
        .with_context(|| format!("Failed to protect encrypted file: {}...", dst.display()))?;
    Ok(())
}

/// Recursively zip the contents of a directory.
pub fn zip_dir(
    src: &Path,
    dst: &Path,
    compression_level: i64,
    exclude_patterns: &[String],
) -> Result<()> {
    let settings = BackupSettings {
        compression_level,
        exclude_patterns: exclude_patterns.to_vec(),
        ..BackupSettings::default()
    };

    let (folders, files) = collect(src, &settings)?;
    write_zip(dst, &folders, &files, &settings, None)
}

/// Zip a directory, using the settings from the config file.
pub fn zip_dir_with_settings(src: &Path, dst: &Path, settings: &BackupSettings) -> Result<()> {
    zip_dir(
        src,
        dst,
        settings.compression_level,
        &settings.exclude_patterns,
    )
}

/// Zip a directory and record what went into the archive.
///
/// The manifest is written inside the archive, so a locked backup keeps its
/// manifest locked too.
pub fn zip_dir_with_manifest(
    src: &Path,
    dst: &Path,
    settings: &BackupSettings,
    manifest: &super::manifest::Manifest,
) -> Result<()> {
    let (folders, files) = collect(src, settings)?;

    write_zip(dst, &folders, &files, settings, Some(manifest))
}

/// Back up a folder or a single file straight into an encrypted archive. The
/// plaintext zip is never written to disk.
pub fn backup_encrypted(
    src: &Path,
    dst: &Path,
    password: &str,
    encryption: &crate::config::EncryptionSettings,
    settings: &BackupSettings,
    manifest: &super::manifest::Manifest,
) -> Result<()> {
    let (folders, files) = entries_for(src, settings)?;
    write_zip_encrypted(
        dst,
        password,
        encryption,
        &folders,
        &files,
        settings,
        Some(manifest),
    )
}

/// Zip a single file into a one-entry archive.
pub fn backup_single_file(src: &Path, dst: &Path, compression_level: i64) -> Result<()> {
    let settings = BackupSettings {
        compression_level,
        ..BackupSettings::default()
    };

    let name = src
        .file_name()
        .context("Invalid file name...")?
        .to_string_lossy()
        .to_string();
    write_zip(dst, &[], &[(name, src.to_path_buf())], &settings, None)
}

/// Zip a single file and record what went into the archive.
pub fn backup_single_file_with_manifest(
    src: &Path,
    dst: &Path,
    settings: &BackupSettings,
    manifest: &super::manifest::Manifest,
) -> Result<()> {
    let name = src
        .file_name()
        .context("Invalid file name...")?
        .to_string_lossy()
        .to_string();

    write_zip(
        dst,
        &[],
        &[(name, src.to_path_buf())],
        settings,
        Some(manifest),
    )
}

/// The entries that make up a backup of `src`: either a folder's contents, or
/// one file.
pub(super) fn entries_for(
    src: &Path,
    settings: &BackupSettings,
) -> Result<(Vec<String>, Vec<Entry>)> {
    if src.is_file() {
        let name = src
            .file_name()
            .context("Invalid file name...")?
            .to_string_lossy()
            .to_string();
        Ok((Vec::new(), vec![(name, src.to_path_buf())]))
    } else {
        collect(src, settings)
    }
}

/// A file that goes into an archive: the name inside it, and where it is.
pub(super) type Entry = (String, PathBuf);
