//! SHA-256 checksums and `.sha256` sidecar files for backup archives.

use anyhow::Result;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The path of the `.sha256` file that belongs to an archive.
#[must_use]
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

/// Write the `.sha256` file next to an archive.
pub fn write_checksum(archive: &Path) -> Result<PathBuf> {
    let hash = sha256_file(archive)?;

    let sidecar = sidecar_path(archive);

    let mut file = crate::file::create_private_file(&sidecar)?;
    writeln!(
        file,
        "{}  {}",
        hash,
        archive.file_name().unwrap_or_default().to_string_lossy()
    )?;
    Ok(sidecar)
}

/// The result of checking an archive against its checksum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecksumStatus {
    /// The checksum matches.
    Valid,
    /// The checksum does not match.
    Mismatch,
    /// There is no checksum, so the archive could not be checked.
    Missing,
    /// The checksum file is unreadable or malformed, so the backup is broken.
    Broken,
}

/// Check an archive against its `.sha256` file.
pub fn checksum_status(archive: &Path) -> Result<ChecksumStatus> {
    let sidecar = sidecar_path(archive);

    let content = match fs::read_to_string(&sidecar) {
        Ok(content) => content,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(ChecksumStatus::Missing),
        Err(_) => return Ok(ChecksumStatus::Broken),
    };

    let expected = content
        .split_whitespace()
        .next()
        .filter(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()));
    let Some(expected) = expected else {
        return Ok(ChecksumStatus::Broken);
    };

    let actual = sha256_file(archive)?;
    Ok(if expected.eq_ignore_ascii_case(&actual) {
        ChecksumStatus::Valid
    } else {
        ChecksumStatus::Mismatch
    })
}

/// Check an archive's checksum. A missing checksum counts as passing; a broken
/// checksum file does not. Use [`checksum_status`] to tell "checked" from
/// "could not be checked".
pub fn verify_checksum(archive: &Path) -> Result<bool> {
    Ok(matches!(
        checksum_status(archive)?,
        ChecksumStatus::Valid | ChecksumStatus::Missing
    ))
}
