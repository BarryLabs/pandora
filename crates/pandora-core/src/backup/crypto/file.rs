//! Encrypting and decrypting a whole file, one chunk at a time.

use crate::config::EncryptionSettings;
use anyhow::{Context, Result, anyhow, bail};
use chacha20poly1305::{
    ChaCha20Poly1305,
    aead::{Aead, Payload},
};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

use super::format::{
    CHUNK_LEN, FORMAT_V2, FORMAT_V3, FORMAT_V4, HEADER_LEN, KdfParams, MAGIC, NONCE_LEN, SALT_LEN,
    build_header,
};
use super::key::{chunk_aad, chunk_nonce, cipher_for, derive_key};
use super::legacy::decrypt_legacy;
use super::legacy::decrypt_v2;
use super::v3::decrypt_v3;

/// The folder a temporary file goes in, so the final rename stays on one
/// filesystem.
pub(super) fn parent_of(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// Whether a file is a locked backup file, rather than a plain archive.
#[must_use]
pub fn is_locked(path: &Path) -> bool {
    let mut magic = [0u8; MAGIC.len()];
    File::open(path)
        .and_then(|mut f| f.read_exact(&mut magic))
        .is_ok_and(|()| &magic == MAGIC)
}

/// Lock a file with a password.
pub fn encrypt_file(
    src: &Path,
    dst: &Path,
    password: &str,
    settings: &EncryptionSettings,
) -> Result<usize> {
    let params = KdfParams::from_settings(settings);
    params.validate()?;

    let salt: [u8; SALT_LEN] = rand::random();
    let base_nonce: [u8; NONCE_LEN] = rand::random();
    let header = build_header(params, FORMAT_V4);

    let key = derive_key(password.as_bytes(), &salt, params)?;
    let cipher = cipher_for(&key)?;

    let mut prefix = Vec::with_capacity(HEADER_LEN + SALT_LEN + NONCE_LEN);
    prefix.extend_from_slice(&header);
    prefix.extend_from_slice(&salt);
    prefix.extend_from_slice(&base_nonce);

    let mut temp = tempfile::NamedTempFile::new_in(parent_of(dst))
        .context("Failed to create a temporary file for the encrypted archive...")?;

    let mut total = 0usize;

    {
        let mut out = BufWriter::new(temp.as_file_mut());
        out.write_all(&prefix)
            .context("Failed to write header...")?;
        total += prefix.len();

        let mut input = BufReader::new(
            File::open(src)
                .with_context(|| format!("Failed to open source file: {}...", src.display()))?,
        );

        let mut buf = vec![0u8; CHUNK_LEN];
        let mut filled = 0usize;
        let mut index = 0u64;

        loop {
            let read = input.read(&mut buf[filled..])?;
            if read == 0 {
                break;
            }
            filled += read;

            if filled == buf.len() {
                total += write_chunk(
                    &mut out,
                    &cipher,
                    &prefix,
                    &base_nonce,
                    index,
                    &buf[..filled],
                )?;
                filled = 0;
                index += 1;
            }
        }

        if filled > 0 {
            total += write_chunk(
                &mut out,
                &cipher,
                &prefix,
                &base_nonce,
                index,
                &buf[..filled],
            )?;
        }

        let final_index = index
            .checked_add(u64::from(filled > 0))
            .context("Too many encrypted chunks...")?;
        total += write_chunk(&mut out, &cipher, &prefix, &base_nonce, final_index, &[])
            .context("Failed to write authenticated end of stream...")?;

        out.flush()
            .context("Failed to flush the encrypted archive...")?;
    }

    temp.as_file()
        .sync_all()
        .context("Failed to sync the encrypted archive...")?;

    let temp_path = temp.into_temp_path();
    crate::file::replace_file(&temp_path, dst)
        .with_context(|| format!("Failed to create encrypted file: {}...", dst.display()))?;
    crate::file::restrict(dst)
        .with_context(|| format!("Failed to protect encrypted file: {}...", dst.display()))?;

    Ok(total)
}

/// Encrypt one chunk and write it to the output.
pub(super) fn write_chunk(
    out: &mut impl Write,
    cipher: &ChaCha20Poly1305,
    prefix: &[u8],
    base_nonce: &[u8; NONCE_LEN],
    index: u64,
    plaintext: &[u8],
) -> Result<usize> {
    let len = u32::try_from(plaintext.len()).map_err(|_| anyhow!("Chunk is too large..."))?;
    let aad = chunk_aad(prefix, index, len);
    let nonce = chunk_nonce(base_nonce, index)?;

    let ciphertext = cipher
        .encrypt(
            &nonce,
            Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| anyhow!("Encryption failed..."))?;

    out.write_all(&len.to_le_bytes())
        .context("Failed to write chunk length...")?;
    out.write_all(&ciphertext)
        .context("Failed to write chunk...")?;

    Ok(4 + ciphertext.len())
}

/// Unlock a file. Nothing is written to `dst` unless the whole file checks out.
pub fn decrypt_file(
    src: &Path,
    dst: &Path,
    password: &str,
    settings: &EncryptionSettings,
) -> Result<()> {
    let mut input = BufReader::new(
        File::open(src)
            .with_context(|| format!("Failed to open encrypted file: {}...", src.display()))?,
    );

    let mut magic = [0u8; MAGIC.len()];
    let read = input.read(&mut magic)?;
    if read < MAGIC.len() {
        bail!("Encrypted file too small...");
    }

    if &magic != MAGIC {
        return decrypt_legacy(&mut input, dst, password, settings, magic);
    }

    let mut version = [0u8; 1];
    read_exact(&mut input, &mut version)?;

    let mut params_bytes = [0u8; HEADER_LEN - MAGIC.len() - 1];
    read_exact(&mut input, &mut params_bytes)?;

    let mut header = [0u8; HEADER_LEN];
    header[..MAGIC.len()].copy_from_slice(MAGIC);
    header[MAGIC.len()] = version[0];
    header[MAGIC.len() + 1..].copy_from_slice(&params_bytes);

    match version[0] {
        FORMAT_V4 => decrypt_v3(&mut input, dst, password, &header, true),
        FORMAT_V3 => decrypt_v3(&mut input, dst, password, &header, false),
        FORMAT_V2 => decrypt_v2(&mut input, dst, password, &header),
        other => bail!(
            "Unsupported encrypted file version {other}. This build reads versions {FORMAT_V2}, {FORMAT_V3} and {FORMAT_V4}..."
        ),
    }
}

/// Read exactly `buf.len()` bytes, or fail.
pub(super) fn read_exact(input: &mut impl Read, buf: &mut [u8]) -> Result<()> {
    input.read_exact(buf).with_context(|| {
        format!(
            "Encrypted file is truncated: {} more bytes expected...",
            buf.len()
        )
    })
}
