//! Password-based encryption helpers using Argon2id + ChaCha20-Poly1305.
//!
//! # File format (version 2)
//!
//! | offset | size | field                                          |
//! |--------|------|------------------------------------------------|
//! | 0      | 4    | magic `PNDR`                                   |
//! | 4      | 1    | format version (`2`)                           |
//! | 5      | 4    | Argon2 memory cost in KiB (little-endian u32)  |
//! | 9      | 4    | Argon2 iterations (little-endian u32)          |
//! | 13     | 4    | Argon2 parallelism / lanes (little-endian u32) |
//! | 17     | 16   | Argon2 salt                                    |
//! | 33     | 12   | ChaCha20-Poly1305 nonce                        |
//! | 45     | ...  | ciphertext followed by the 16-byte Poly1305 tag |
//!
//! The first 17 bytes (magic, version, KDF parameters) are used as associated
//! data for the AEAD, so tampering with any header byte makes decryption fail.
//!
//! Because the KDF parameters are stored in the file, decryption no longer
//! depends on the current configuration. Changing `[encryption]` settings only
//! affects newly written archives.
//!
//! # Legacy format (version 1)
//!
//! Files written before the header existed are `salt | nonce | ciphertext`
//! with the KDF parameters taken from the configuration. They are still
//! readable, but are always written in the version 2 format.

use crate::config::EncryptionSettings;
use anyhow::{Context, Result, bail};
use argon2::Argon2;
use chacha20poly1305::{
    ChaCha20Poly1305, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

const MAGIC: &[u8; 4] = b"PNDR";
const FORMAT_VERSION: u8 = 2;
const HEADER_LEN: usize = MAGIC.len() + 1 + 12;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;
const KEY_LEN: usize = 32;

/// Parallelism used for all newly written archives and for legacy files.
const LANES: u32 = 4;
/// Upper bounds applied on both encrypt and decrypt, so a crafted header
/// cannot force unbounded memory or CPU use.
const MAX_MEMORY_KIB: u32 = 1024 * 1024; // 1 GiB
const MAX_ITERATIONS: u32 = 100;
const MAX_LANES: u32 = 16;

/// Argon2id cost parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct KdfParams {
    memory_kib: u32,
    iterations: u32,
    lanes: u32,
}

impl KdfParams {
    fn from_settings(settings: &EncryptionSettings) -> Self {
        Self {
            memory_kib: settings.argon_memory,
            iterations: settings.argon_iterations,
            lanes: LANES,
        }
    }

    fn validate(self) -> Result<()> {
        if !(1..=MAX_LANES).contains(&self.lanes) {
            bail!("Argon2 lanes must be between 1 and {}...", MAX_LANES);
        }
        if self.memory_kib < 8 * self.lanes || self.memory_kib > MAX_MEMORY_KIB {
            bail!(
                "Argon2 memory must be between {} and {} KiB...",
                8 * self.lanes,
                MAX_MEMORY_KIB
            );
        }
        if !(1..=MAX_ITERATIONS).contains(&self.iterations) {
            bail!(
                "Argon2 iterations must be between 1 and {}...",
                MAX_ITERATIONS
            );
        }
        Ok(())
    }

    fn to_bytes(self) -> [u8; 12] {
        let mut out = [0u8; 12];
        out[0..4].copy_from_slice(&self.memory_kib.to_le_bytes());
        out[4..8].copy_from_slice(&self.iterations.to_le_bytes());
        out[8..12].copy_from_slice(&self.lanes.to_le_bytes());
        out
    }

    fn from_bytes(bytes: &[u8]) -> Self {
        let word = |i: usize| {
            let mut buf = [0u8; 4];
            buf.copy_from_slice(&bytes[i * 4..i * 4 + 4]);
            u32::from_le_bytes(buf)
        };
        Self {
            memory_kib: word(0),
            iterations: word(1),
            lanes: word(2),
        }
    }
}

fn build_header(params: KdfParams) -> [u8; HEADER_LEN] {
    let mut header = [0u8; HEADER_LEN];
    header[0..4].copy_from_slice(MAGIC);
    header[4] = FORMAT_VERSION;
    header[5..HEADER_LEN].copy_from_slice(&params.to_bytes());
    header
}

fn derive_key(password: &[u8], salt: &[u8], params: KdfParams) -> Result<[u8; KEY_LEN]> {
    params.validate()?;
    let mut key = [0u8; KEY_LEN];
    let argon_params = argon2::Params::new(
        params.memory_kib,
        params.iterations,
        params.lanes,
        Some(KEY_LEN),
    )
    .map_err(|e| anyhow::anyhow!("Invalid Argon2 parameters: {}...", e))?;

    Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon_params,
    )
    .hash_password_into(password, salt, &mut key)
    .map_err(|e| anyhow::anyhow!("Argon2 key derivation failed: {}...", e))?;
    Ok(key)
}

/// Build a ChaCha20-Poly1305 nonce from its bytes. The length is checked here, so a bad
/// nonce is an error rather than a panic.
fn nonce_from(bytes: &[u8]) -> Result<Nonce> {
    Nonce::try_from(bytes).map_err(|_| anyhow::anyhow!("Invalid nonce length..."))
}

fn cipher_for(key: &[u8; KEY_LEN]) -> Result<ChaCha20Poly1305> {
    ChaCha20Poly1305::new_from_slice(key).map_err(|_| anyhow::anyhow!("Invalid key length..."))
}

/// Encrypt a file with a password-derived key and write the version 2 format to `dst`.
///
/// Returns the total number of bytes written.
pub fn encrypt_file(
    src: &Path,
    dst: &Path,
    password: &str,
    settings: &EncryptionSettings,
) -> Result<usize> {
    let params = KdfParams::from_settings(settings);
    params.validate()?;

    let mut plaintext = Vec::new();
    File::open(src)
        .with_context(|| format!("Failed to open source file: {}...", src.display()))?
        .read_to_end(&mut plaintext)
        .context("Failed to read source file...")?;

    let salt: [u8; SALT_LEN] = rand::random();
    let nonce_bytes: [u8; NONCE_LEN] = rand::random();
    let header = build_header(params);

    let key = derive_key(password.as_bytes(), &salt, params)?;
    let ciphertext = cipher_for(&key)?
        .encrypt(
            &nonce_from(&nonce_bytes)?,
            Payload {
                msg: &plaintext,
                aad: &header,
            },
        )
        .map_err(|_| anyhow::anyhow!("Encryption failed..."))?;

    let mut output = File::create(dst)
        .with_context(|| format!("Failed to create encrypted file: {}...", dst.display()))?;
    output
        .write_all(&header)
        .context("Failed to write header...")?;
    output.write_all(&salt).context("Failed to write salt...")?;
    output
        .write_all(&nonce_bytes)
        .context("Failed to write nonce...")?;
    output
        .write_all(&ciphertext)
        .context("Failed to write ciphertext...")?;

    Ok(HEADER_LEN + SALT_LEN + NONCE_LEN + ciphertext.len())
}

/// Decrypt a file created by [`encrypt_file`] and write the plaintext to `dst`.
///
/// Version 2 files use the KDF parameters stored in their header. Legacy
/// (headerless) files use the parameters in `settings`. Nothing is written to
/// `dst` unless authentication succeeds.
pub fn decrypt_file(
    src: &Path,
    dst: &Path,
    password: &str,
    settings: &EncryptionSettings,
) -> Result<()> {
    let mut data = Vec::new();
    File::open(src)
        .with_context(|| format!("Failed to open encrypted file: {}...", src.display()))?
        .read_to_end(&mut data)
        .context("Failed to read encrypted file...")?;

    let plaintext = if data.starts_with(MAGIC) {
        decrypt_v2(&data, password)?
    } else {
        decrypt_legacy(&data, password, settings)?
    };

    File::create(dst)
        .with_context(|| format!("Failed to create output file: {}...", dst.display()))?
        .write_all(&plaintext)
        .context("Failed to write decrypted data...")?;
    Ok(())
}

fn decrypt_v2(data: &[u8], password: &str) -> Result<Vec<u8>> {
    if data.len() < HEADER_LEN + SALT_LEN + NONCE_LEN + TAG_LEN {
        bail!("Encrypted file too small...");
    }

    let header = &data[..HEADER_LEN];
    if header[4] != FORMAT_VERSION {
        bail!(
            "Unsupported encrypted file version {}. This build reads version {}...",
            header[4],
            FORMAT_VERSION
        );
    }
    let params = KdfParams::from_bytes(&header[5..HEADER_LEN]);

    let (salt, rest) = data[HEADER_LEN..].split_at(SALT_LEN);
    let (nonce, ciphertext) = rest.split_at(NONCE_LEN);

    let key = derive_key(password.as_bytes(), salt, params)?;
    cipher_for(&key)?
        .decrypt(
            &nonce_from(nonce)?,
            Payload {
                msg: ciphertext,
                aad: header,
            },
        )
        .map_err(|_| anyhow::anyhow!("Decryption failed..."))
}

fn decrypt_legacy(data: &[u8], password: &str, settings: &EncryptionSettings) -> Result<Vec<u8>> {
    if data.len() < SALT_LEN + NONCE_LEN + TAG_LEN {
        bail!("Encrypted file too small...");
    }

    let params = KdfParams::from_settings(settings);
    let (salt, rest) = data.split_at(SALT_LEN);
    let (nonce, ciphertext) = rest.split_at(NONCE_LEN);

    let key = derive_key(password.as_bytes(), salt, params)?;
    cipher_for(&key)?
        .decrypt(&nonce_from(nonce)?, ciphertext)
        .map_err(|_| anyhow::anyhow!("Decryption failed..."))
}

/// Read a password from the `PANDORA_PASSWORD` environment variable if it is set,
/// otherwise prompt the user interactively.
pub fn read_password(label: &str) -> Result<String> {
    if let Ok(pass) = std::env::var("PANDORA_PASSWORD") {
        if pass.is_empty() {
            bail!("PANDORA_PASSWORD is set but empty...");
        }
        return Ok(pass);
    }

    rpassword::prompt_password(format!("{}: ", label))
        .with_context(|| format!("Failed to read {}...", label.to_lowercase()))
}

/// Prompt for a password once, rejecting empty input.
pub fn get_password() -> Result<String> {
    let pass = read_password("Enter password")?;
    if pass.trim().is_empty() {
        bail!("Password cannot be empty...");
    }
    Ok(pass)
}

/// Prompt for a password twice and ensure both entries match.
///
/// Like [`read_password`], this returns `PANDORA_PASSWORD` directly when set
/// and non-empty instead of prompting.
pub fn get_password_confirm() -> Result<String> {
    if let Ok(pass) = std::env::var("PANDORA_PASSWORD") {
        if pass.is_empty() {
            bail!("PANDORA_PASSWORD is set but empty...");
        }
        return Ok(pass);
    }

    let pass = rpassword::prompt_password("Enter encryption password: ")
        .context("Failed to read password...")?;
    let confirm = rpassword::prompt_password("Confirm password: ")
        .context("Failed to read password confirmation...")?;
    if pass != confirm {
        bail!("Passwords do not match...");
    }
    if pass.is_empty() {
        bail!("Password cannot be empty...");
    }
    Ok(pass)
}
