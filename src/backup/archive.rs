//! Creating and extracting zip archives of save data.

use crate::config::BackupSettings;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use zip::write::FileOptions;

/// Check whether a path matches any of the configured exclude patterns.
pub fn should_exclude(path: &Path, patterns: &[String]) -> bool {
    if patterns.is_empty() {
        return false;
    }

    let path_str = path.to_string_lossy();

    patterns.iter().any(|pattern| {
        if pattern.contains('*') || pattern.contains('?') {
            match (pattern.strip_prefix('*'), pattern.strip_suffix('*')) {
                (Some(_), Some(_)) if pattern.len() > 2 => {
                    path_str.contains(&pattern[1..pattern.len() - 1])
                }
                (Some(suffix), _) => path_str.ends_with(suffix),
                (_, Some(prefix)) => path_str.starts_with(prefix),
                _ => path_str.contains(pattern),
            }
        } else {
            path_str.contains(pattern)
        }
    })
}

/// Recursively zip the contents of a directory.
pub fn zip_dir(
    src: &Path,
    dst: &Path,
    compression_level: i64,
    exclude_patterns: &[String],
) -> Result<()> {
    let file = fs::File::create(dst)?;
    let mut zip = zip::ZipWriter::new(file);

    let level = compression_level.clamp(0, 9);

    // Level 0 means "store" (no compression); other levels use Deflate.
    let options: FileOptions<()> = if level == 0 {
        FileOptions::default().compression_method(zip::CompressionMethod::Stored)
    } else {
        FileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(level))
    };

    for entry in WalkDir::new(src) {
        let entry = entry?;
        let path = entry.path();

        if should_exclude(path, exclude_patterns) {
            continue;
        }

        let relative = path.strip_prefix(src)?;
        let name = relative.to_string_lossy().replace('\\', "/");

        if entry.file_type().is_file() {
            zip.start_file(name, options)?;
            let mut f = fs::File::open(path)?;
            std::io::copy(&mut f, &mut zip)?;
        } else if !name.is_empty() {
            zip.add_directory(name, options)?;
        }
    }
    zip.finish()?;
    Ok(())
}

/// Zip a directory using compression and exclusion settings from the config.
pub fn zip_dir_with_settings(src: &Path, dst: &Path, settings: &BackupSettings) -> Result<()> {
    zip_dir(
        src,
        dst,
        settings.compression_level,
        &settings.exclude_patterns,
    )
}

/// Zip a single file into a one-entry archive.
pub fn backup_single_file(src: &Path, dst: &Path, compression_level: i64) -> Result<()> {
    let file = fs::File::create(dst)?;
    let mut zip = zip::ZipWriter::new(file);

    let level = compression_level.clamp(0, 9);

    let options: FileOptions<()> = if level == 0 {
        FileOptions::default().compression_method(zip::CompressionMethod::Stored)
    } else {
        FileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(level))
    };

    let name = src.file_name().context("Invalid file name...")?;
    zip.start_file(name.to_string_lossy(), options)?;
    let mut f = fs::File::open(src)?;
    std::io::copy(&mut f, &mut zip)?;
    zip.finish()?;
    Ok(())
}

/// Extract a zip archive into a directory.
pub fn unzip_file(src: &Path, dst: &Path) -> Result<()> {
    let file = fs::File::open(src)?;
    let mut archive = zip::ZipArchive::new(file)?;

    fs::create_dir_all(dst)?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = dst.join(file.mangled_name()?);

        if file.is_dir() {
            fs::create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut outfile = fs::File::create(&outpath)?;
            std::io::copy(&mut file, &mut outfile)?;
        }
    }
    Ok(())
}
