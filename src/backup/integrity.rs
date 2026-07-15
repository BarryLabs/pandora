//! SHA-256 checksums and `.sha256` sidecar files for backup archives.

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Path of the `.sha256` sidecar that belongs to an archive (`<name>.sha256`).
pub fn sidecar_path(archive: &Path) -> PathBuf {
    let mut sidecar_name = archive.file_name().unwrap_or_default().to_os_string();
    sidecar_name.push(".sha256");
    archive.with_file_name(sidecar_name)
}

/// Compute the SHA-256 digest of a file.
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

    let sidecar = sidecar_path(archive);

    let mut file = fs::File::create(&sidecar)?;
    writeln!(
        file,
        "{}  {}",
        hash,
        archive.file_name().unwrap_or_default().to_string_lossy()
    )?;
    Ok(sidecar)
}

/// Outcome of comparing an archive against its sidecar checksum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecksumStatus {
    /// The sidecar exists and matches the archive contents.
    Valid,
    /// The sidecar exists but does not match the archive contents.
    Mismatch,
    /// No sidecar exists, so the archive could not be verified.
    Missing,
}

/// Compare an archive against its `.sha256` sidecar.
pub fn checksum_status(archive: &Path) -> Result<ChecksumStatus> {
    let sidecar = sidecar_path(archive);

    if !sidecar.exists() {
        return Ok(ChecksumStatus::Missing);
    }

    let content = fs::read_to_string(&sidecar)?;
    let expected = content
        .split_whitespace()
        .next()
        .context("Invalid checksum file format...")?;

    let actual = sha256_file(archive)?;
    Ok(if expected == actual {
        ChecksumStatus::Valid
    } else {
        ChecksumStatus::Mismatch
    })
}

/// Read and verify a sidecar checksum for an archive.
///
/// A missing sidecar is treated as passing. Use [`checksum_status`] to
/// distinguish "verified" from "not verifiable".
pub fn verify_checksum(archive: &Path) -> Result<bool> {
    Ok(checksum_status(archive)? != ChecksumStatus::Mismatch)
}
