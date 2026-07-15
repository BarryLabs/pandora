use crate::config::BackupSettings;
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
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

pub fn zip_dir_with_settings(src: &Path, dst: &Path, settings: &BackupSettings) -> Result<()> {
    zip_dir(
        src,
        dst,
        settings.compression_level,
        &settings.exclude_patterns,
    )
}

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

/// Compute the SHA-256 checksum of a file.
pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Write a sidecar `.sha256` checksum file next to an archive.
pub fn write_checksum(archive: &Path) -> Result<PathBuf> {
    let hash = sha256_file(archive)?;

    // archive.zip -> archive.zip.sha256
    let mut sidecar_name = archive.file_name().unwrap_or_default().to_os_string();
    sidecar_name.push(".sha256");
    let sidecar = archive.with_file_name(sidecar_name);

    let mut file = fs::File::create(&sidecar)?;
    writeln!(
        file,
        "{}  {}",
        hash,
        archive.file_name().unwrap_or_default().to_string_lossy()
    )?;
    Ok(sidecar)
}

/// Read and verify a sidecar checksum for an archive.
pub fn verify_checksum(archive: &Path) -> Result<bool> {
    let mut sidecar_name = archive.file_name().unwrap_or_default().to_os_string();
    sidecar_name.push(".sha256");
    let sidecar = archive.with_file_name(sidecar_name);

    if !sidecar.exists() {
        // No checksum available: treat as unverified but not a failure.
        return Ok(true);
    }

    let content = fs::read_to_string(&sidecar)?;
    let expected = content
        .split_whitespace()
        .next()
        .context("Invalid checksum file format...")?;

    let actual = sha256_file(archive)?;
    Ok(expected == actual)
}
