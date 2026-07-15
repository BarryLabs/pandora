use crate::config::EncryptionSettings;
use anyhow::{Context, Result, bail};
use argon2::Argon2;
use chacha20poly1305::{
    ChaCha20Poly1305, Nonce,
    aead::{Aead, KeyInit},
};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;

fn derive_key(
    password: &[u8],
    salt: &[u8],
    settings: &EncryptionSettings,
) -> Result<[u8; KEY_LEN]> {
    let mut key = [0u8; KEY_LEN];
    let params = argon2::Params::new(
        settings.argon_memory,
        settings.argon_iterations,
        4,
        Some(KEY_LEN),
    )
    .map_err(|e| anyhow::anyhow!("Failed to create Argon2 params: {}...", e))?;

    let argon2 = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    argon2
        .hash_password_into(password, salt, &mut key)
        .map_err(|e| anyhow::anyhow!("Argon2 key derivation failed: {}...", e))?;
    Ok(key)
}

pub fn encrypt_file(
    src: &Path,
    dst: &Path,
    password: &str,
    settings: &EncryptionSettings,
) -> Result<usize> {
    let mut plaintext = Vec::new();
    File::open(src)
        .with_context(|| format!("Failed to open source file: {}...", src.display()))?
        .read_to_end(&mut plaintext)
        .context("Failed to read source file...")?;

    let salt: [u8; SALT_LEN] = rand::random();
    let nonce_bytes: [u8; NONCE_LEN] = rand::random();
    let nonce = Nonce::from_slice(&nonce_bytes);

    let key = derive_key(password.as_bytes(), &salt, settings)?;
    let cipher = ChaCha20Poly1305::new_from_slice(&key)
        .map_err(|_| anyhow::anyhow!("Invalid key length..."))?;
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .map_err(|_| anyhow::anyhow!("Encryption failed..."))?;

    let mut output = File::create(dst)
        .with_context(|| format!("Failed to create encrypted file: {}...", dst.display()))?;
    output.write_all(&salt).context("Failed to write salt...")?;
    output
        .write_all(&nonce_bytes)
        .context("Failed to write nonce...")?;
    output
        .write_all(&ciphertext)
        .context("Failed to write ciphertext...")?;

    Ok(SALT_LEN + NONCE_LEN + ciphertext.len())
}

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

    if data.len() < SALT_LEN + NONCE_LEN + 16 {
        bail!("Encrypted file too small...");
    }

    let (salt, rest) = data.split_at(SALT_LEN);
    let (nonce_bytes, ciphertext) = rest.split_at(NONCE_LEN);
    let nonce = Nonce::from_slice(nonce_bytes);

    let key = derive_key(password.as_bytes(), salt, settings)?;
    let cipher = ChaCha20Poly1305::new_from_slice(&key)
        .map_err(|_| anyhow::anyhow!("Invalid key length..."))?;
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| anyhow::anyhow!("Decryption failed..."))?;

    File::create(dst)
        .with_context(|| format!("Failed to create output file: {}...", dst.display()))?
        .write_all(&plaintext)
        .context("Failed to write decrypted data...")?;
    Ok(())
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

pub fn get_password() -> Result<String> {
    let pass = read_password("Enter password")?;
    if pass.trim().is_empty() {
        bail!("Password cannot be empty...");
    }
    Ok(pass)
}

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

pub fn encrypted_path(path: &Path) -> std::path::PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".enc");
    path.with_file_name(name)
}
