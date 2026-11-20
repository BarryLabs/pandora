//! Deriving the key from the password, and the nonces and cipher built from it.

use anyhow::{Result, anyhow};
use argon2::Argon2;
use chacha20poly1305::{ChaCha20Poly1305, Nonce, aead::KeyInit};

use super::format::{KEY_LEN, KdfParams, NONCE_LEN};

pub(super) fn derive_key(password: &[u8], salt: &[u8], params: KdfParams) -> Result<[u8; KEY_LEN]> {
    params.validate()?;
    let mut key = [0u8; KEY_LEN];
    let argon_params = argon2::Params::new(
        params.memory_kib,
        params.iterations,
        params.lanes,
        Some(KEY_LEN),
    )
    .map_err(|e| anyhow!("Invalid Argon2 parameters: {e}..."))?;

    Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon_params,
    )
    .hash_password_into(password, salt, &mut key)
    .map_err(|e| anyhow!("Argon2 key derivation failed: {e}..."))?;
    Ok(key)
}

/// Build a nonce from its bytes.
pub(super) fn nonce_from(bytes: &[u8]) -> Result<Nonce> {
    Nonce::try_from(bytes).map_err(|_| anyhow!("Invalid nonce length..."))
}

/// The nonce for one chunk: the base nonce with the chunk number in it.
pub(super) fn chunk_nonce(base: &[u8; NONCE_LEN], index: u64) -> Result<Nonce> {
    let mut nonce = *base;
    nonce[4..NONCE_LEN].copy_from_slice(&index.to_le_bytes());
    nonce_from(&nonce)
}

/// The signed part of a chunk: the file prefix, the chunk number, and the
/// chunk length.
pub(super) fn chunk_aad(prefix: &[u8], index: u64, len: u32) -> Vec<u8> {
    let mut aad = Vec::with_capacity(prefix.len() + 12);
    aad.extend_from_slice(prefix);
    aad.extend_from_slice(&index.to_le_bytes());
    aad.extend_from_slice(&len.to_le_bytes());
    aad
}

pub(super) fn cipher_for(key: &[u8; KEY_LEN]) -> Result<ChaCha20Poly1305> {
    ChaCha20Poly1305::new_from_slice(key).map_err(|_| anyhow!("Invalid key length..."))
}
