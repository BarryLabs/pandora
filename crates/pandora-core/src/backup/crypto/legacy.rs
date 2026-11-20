//! Reading the older formats, versions 1 and 2, so old backups still open.

use crate::config::EncryptionSettings;
use anyhow::{Result, anyhow};
use chacha20poly1305::aead::{Aead, Payload};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use super::atomic::write_atomic;
use super::file::read_exact;
use super::format::{HEADER_LEN, KdfParams, MAGIC, NONCE_LEN, SALT_LEN};
use super::key::{cipher_for, derive_key, nonce_from};

pub(super) fn decrypt_v2(
    input: &mut BufReader<File>,
    dst: &Path,
    password: &str,
    header: &[u8; HEADER_LEN],
) -> Result<()> {
    let mut salt = [0u8; SALT_LEN];
    read_exact(input, &mut salt)?;
    let mut nonce_bytes = [0u8; NONCE_LEN];
    read_exact(input, &mut nonce_bytes)?;

    let params = KdfParams::from_bytes(&header[5..HEADER_LEN]);
    let key = derive_key(password.as_bytes(), &salt, params)?;
    let cipher = cipher_for(&key)?;

    let mut ciphertext = Vec::new();
    input.read_to_end(&mut ciphertext)?;

    let plaintext = cipher
        .decrypt(
            &nonce_from(&nonce_bytes)?,
            Payload {
                msg: &ciphertext,
                aad: header,
            },
        )
        .map_err(|_| anyhow!("Decryption failed..."))?;

    write_atomic(dst, &plaintext)
}

pub(super) fn decrypt_legacy(
    input: &mut BufReader<File>,
    dst: &Path,
    password: &str,
    settings: &EncryptionSettings,
    magic_prefix: [u8; MAGIC.len()],
) -> Result<()> {
    let mut salt = [0u8; SALT_LEN];
    salt[..magic_prefix.len()].copy_from_slice(&magic_prefix);
    read_exact(input, &mut salt[magic_prefix.len()..])?;

    let mut nonce_bytes = [0u8; NONCE_LEN];
    read_exact(input, &mut nonce_bytes)?;

    let params = KdfParams::from_settings(settings);
    let key = derive_key(password.as_bytes(), &salt, params)?;
    let cipher = cipher_for(&key)?;

    let mut ciphertext = Vec::new();
    input.read_to_end(&mut ciphertext)?;

    // Older archives do not record the key settings they were locked with, so
    // they are only readable with the settings in force when they were made.
    // Say so, because that is the usual cause of a failure here.
    let plaintext = cipher
        .decrypt(
            &nonce_from(&nonce_bytes)?,
            Payload {
                msg: &ciphertext,
                aad: &[],
            },
        )
        .map_err(|_| {
            anyhow!(
                "Decryption failed. This is an older locked backup, which only opens with the \
                 password it was made with and the encryption settings it was made under. \
                 If you have changed the [encryption] settings since, restore them and try again..."
            )
        })?;

    write_atomic(dst, &plaintext)
}
