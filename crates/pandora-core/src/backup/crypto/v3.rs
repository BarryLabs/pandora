//! Reading the chunked formats, versions 3 and 4.

use anyhow::{Context, Result, anyhow, bail};
use chacha20poly1305::aead::{Aead, Payload};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

use super::file::parent_of;
use super::file::read_exact;
use super::format::{CHUNK_LEN, HEADER_LEN, KdfParams, NONCE_LEN, SALT_LEN, TAG_LEN};
use super::key::{chunk_aad, chunk_nonce, cipher_for, derive_key};

pub(super) fn decrypt_v3(
    input: &mut BufReader<File>,
    dst: &Path,
    password: &str,
    header: &[u8; HEADER_LEN],
    authenticated_end: bool,
) -> Result<()> {
    let mut salt = [0u8; SALT_LEN];
    read_exact(input, &mut salt)?;
    let mut base_nonce = [0u8; NONCE_LEN];
    read_exact(input, &mut base_nonce)?;

    let mut prefix = Vec::with_capacity(HEADER_LEN + SALT_LEN + NONCE_LEN);
    prefix.extend_from_slice(header);
    prefix.extend_from_slice(&salt);
    prefix.extend_from_slice(&base_nonce);

    let params = KdfParams::from_bytes(&header[5..HEADER_LEN]);
    let key = derive_key(password.as_bytes(), &salt, params)?;
    let cipher = cipher_for(&key)?;

    let mut temp = tempfile::NamedTempFile::new_in(parent_of(dst))
        .context("Failed to create a temporary file for the decrypted archive...")?;

    {
        let mut out = BufWriter::new(temp.as_file_mut());
        let mut index = 0u64;

        loop {
            let mut len_bytes = [0u8; 4];
            read_exact(input, &mut len_bytes)?;
            let len = u32::from_le_bytes(len_bytes) as usize;

            if len == 0 && !authenticated_end {
                break;
            }

            if len > CHUNK_LEN {
                bail!("Encrypted chunk is larger than the maximum of {CHUNK_LEN} bytes...");
            }

            let mut ciphertext = vec![0u8; len + TAG_LEN];
            read_exact(input, &mut ciphertext)?;

            let aad = chunk_aad(&prefix, index, u32::try_from(len).unwrap_or(u32::MAX));
            let nonce = chunk_nonce(&base_nonce, index)?;

            let plaintext = cipher
                .decrypt(
                    &nonce,
                    Payload {
                        msg: &ciphertext,
                        aad: &aad,
                    },
                )
                .map_err(|_| anyhow!("Decryption failed..."))?;

            if len == 0 {
                break;
            }
            out.write_all(&plaintext)
                .context("Failed to write chunk...")?;
            index = index
                .checked_add(1)
                .context("Too many encrypted chunks...")?;
        }

        if input.read(&mut [0u8; 1])? != 0 {
            bail!("Encrypted file has trailing data...");
        }
        out.flush()
            .context("Failed to flush the decrypted archive...")?;
    }

    temp.as_file()
        .sync_all()
        .context("Failed to sync the decrypted archive...")?;

    let temp_path = temp.into_temp_path();
    crate::file::replace_file(&temp_path, dst)
        .with_context(|| format!("Failed to create output file: {}...", dst.display()))?;

    Ok(())
}
