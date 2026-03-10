use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use zip::write::FileOptions;

pub fn sanitize(name: &str) -> String {
    name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_")
}

fn should_exclude(path: &Path, patterns: &[String]) -> bool {
    if patterns.is_empty() {
        return false;
    }

    let path_str = path.to_string_lossy();

    patterns.iter().any(|pattern| {
        if pattern.contains('*') || pattern.contains('?') {
            if pattern.starts_with('*') && pattern.ends_with('*') {
                path_str.contains(&pattern[1..pattern.len() - 1])
            } else if pattern.starts_with('*') {
                path_str.ends_with(&pattern[1..])
            } else if pattern.ends_with('*') {
                path_str.starts_with(&pattern[..pattern.len() - 1])
            } else {
                path_str.contains(pattern)
            }
        } else {
            path_str.contains(pattern)
        }
    })
}

pub fn zip_dir(
    src: &Path,
    dst: &Path,
    compression_level: i64,
    exclude_patterns: &[String],
) -> Result<()> {
    let file = fs::File::create(dst)?;
    let mut zip = zip::ZipWriter::new(file);

    let level = compression_level.clamp(0, 9);

    // Fix: Level 0 (no compression) requires Stored method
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
        } else if !relative.as_os_str().is_empty() {
            zip.add_directory(name, options)?;
        }
    }
    zip.finish()?;
    Ok(())
}

pub fn zip_dir_with_settings(
    src: &Path,
    dst: &Path,
    settings: &crate::config::BackupSettings,
) -> Result<()> {
    zip_dir(
        src,
        dst,
        settings.compression_level,
        &settings.exclude_patterns,
    )
}

pub fn unzip_file(src: &Path, dst: &Path) -> Result<()> {
    let file = fs::File::open(src)?;
    let mut archive = zip::ZipArchive::new(file)?;

    fs::create_dir_all(dst)?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = dst.join(file.mangled_name());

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

pub fn clear_dir(dir: &Path) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(&path)
                .with_context(|| format!("Failed to remove directory {}...", path.display()))?;
        } else {
            fs::remove_file(&path)
                .with_context(|| format!("Failed to remove file {}...", path.display()))?;
        }
    }
    Ok(())
}
