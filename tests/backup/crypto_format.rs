//! Tests for the version 2 encrypted file format and legacy compatibility.

use pandora::backup::crypto::{decrypt_file, encrypt_file};
use pandora::config::EncryptionSettings;
use std::fs;
use std::path::Path;
use tempfile::tempdir;

const PLAINTEXT: &[u8] = b"save data that must survive the format change";

fn settings(memory: u32, iterations: u32) -> EncryptionSettings {
    EncryptionSettings {
        argon_memory: memory,
        argon_iterations: iterations,
    }
}

/// Write a version 1 (headerless) file exactly as the old code did.
fn write_legacy_file(dst: &Path, password: &str, s: &EncryptionSettings) {
    use argon2::{Algorithm, Argon2, Params, Version};
    use chacha20poly1305::{
        ChaCha20Poly1305, Nonce,
        aead::{Aead, KeyInit},
    };

    let salt = [7u8; 16];
    let nonce = [9u8; 12];

    let params = Params::new(s.argon_memory, s.argon_iterations, 4, Some(32)).unwrap();
    let mut key = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), &salt, &mut key)
        .unwrap();

    let cipher = ChaCha20Poly1305::new_from_slice(&key).unwrap();
    let ciphertext = cipher
        .encrypt(&Nonce::try_from(&nonce[..]).unwrap(), PLAINTEXT)
        .unwrap();

    let mut out = Vec::new();
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);
    fs::write(dst, out).unwrap();
}

#[test]
fn encrypted_file_starts_with_magic_and_version() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    fs::write(&src, PLAINTEXT).unwrap();

    encrypt_file(&src, &enc, "pw", &settings(65536, 2)).unwrap();

    let bytes = fs::read(&enc).unwrap();
    assert_eq!(&bytes[0..4], b"PNDR");
    assert_eq!(bytes[4], 2);
}

#[test]
fn decrypt_uses_parameters_stored_in_header() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    let out = dir.path().join("out.bin");
    fs::write(&src, PLAINTEXT).unwrap();

    // Encrypt with one set of costs, then decrypt with a config that has
    // different costs. Decryption must still succeed.
    encrypt_file(&src, &enc, "pw", &settings(65536, 2)).unwrap();
    decrypt_file(&enc, &out, "pw", &settings(32768, 5)).unwrap();

    assert_eq!(fs::read(&out).unwrap(), PLAINTEXT);
}

#[test]
fn legacy_headerless_file_still_decrypts() {
    let dir = tempdir().unwrap();
    let enc = dir.path().join("old.zip.enc");
    let out = dir.path().join("old.bin");
    let s = settings(65536, 2);

    write_legacy_file(&enc, "pw", &s);
    decrypt_file(&enc, &out, "pw", &s).unwrap();

    assert_eq!(fs::read(&out).unwrap(), PLAINTEXT);
}

#[test]
fn tampered_header_is_rejected() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    let out = dir.path().join("out.bin");
    fs::write(&src, PLAINTEXT).unwrap();

    let s = settings(65536, 2);
    encrypt_file(&src, &enc, "pw", &s).unwrap();

    // Change the iteration count in the header. The key derivation changes,
    // and the header is authenticated as associated data, so this must fail.
    let mut bytes = fs::read(&enc).unwrap();
    bytes[9] ^= 0x01;
    fs::write(&enc, &bytes).unwrap();

    assert!(decrypt_file(&enc, &out, "pw", &s).is_err());
    assert!(!out.exists(), "No output should be written on failure...");
}

#[test]
fn absurd_header_parameters_are_rejected_before_derivation() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    let out = dir.path().join("out.bin");
    fs::write(&src, PLAINTEXT).unwrap();

    let s = settings(65536, 2);
    encrypt_file(&src, &enc, "pw", &s).unwrap();

    // Overwrite the memory cost with u32::MAX (bytes 5..9).
    let mut bytes = fs::read(&enc).unwrap();
    bytes[5..9].copy_from_slice(&u32::MAX.to_le_bytes());
    fs::write(&enc, &bytes).unwrap();

    let err = decrypt_file(&enc, &out, "pw", &s).unwrap_err();
    assert!(
        format!("{:#}", err).contains("memory"),
        "Expected a memory range error, got: {:#}",
        err
    );
}

#[test]
fn encrypt_rejects_out_of_range_settings() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    fs::write(&src, PLAINTEXT).unwrap();

    // Refuse to write a backup that could never be decrypted again.
    assert!(encrypt_file(&src, &enc, "pw", &settings(65536, 0)).is_err());
    assert!(encrypt_file(&src, &enc, "pw", &settings(4, 2)).is_err());
    assert!(!enc.exists());
}
