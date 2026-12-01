//! Tests for the encrypted file format and backward compatibility.

use pandora_core::backup::crypto::{decrypt_file, encrypt_file};
use pandora_core::config::EncryptionSettings;
use std::fs;
use std::path::Path;
use tempfile::tempdir;

const PLAINTEXT: &[u8] = b"save data that must survive the format change";

const fn settings(memory: u32, iterations: u32) -> EncryptionSettings {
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

/// Write a version 2 file exactly as the previous format did.
fn write_v2_file(dst: &Path, password: &str, s: &EncryptionSettings) {
    use argon2::{Algorithm, Argon2, Params, Version};
    use chacha20poly1305::{
        ChaCha20Poly1305, Nonce,
        aead::{Aead, KeyInit, Payload},
    };

    let salt = [3u8; 16];
    let nonce = [5u8; 12];

    let params = Params::new(s.argon_memory, s.argon_iterations, 4, Some(32)).unwrap();
    let mut key = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), &salt, &mut key)
        .unwrap();

    let mut header = [0u8; 17];
    header[0..4].copy_from_slice(b"PNDR");
    header[4] = 2;
    header[5..9].copy_from_slice(&s.argon_memory.to_le_bytes());
    header[9..13].copy_from_slice(&s.argon_iterations.to_le_bytes());
    header[13..17].copy_from_slice(&4u32.to_le_bytes());

    let cipher = ChaCha20Poly1305::new_from_slice(&key).unwrap();
    let ciphertext = cipher
        .encrypt(
            &Nonce::try_from(&nonce[..]).unwrap(),
            Payload {
                msg: PLAINTEXT,
                aad: &header,
            },
        )
        .unwrap();

    let mut out = Vec::new();
    out.extend_from_slice(&header);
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
    assert_eq!(bytes[4], 4);
}

#[test]
fn decrypt_uses_parameters_stored_in_header() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    let out = dir.path().join("out.bin");
    fs::write(&src, PLAINTEXT).unwrap();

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
fn version_two_file_still_decrypts() {
    let dir = tempdir().unwrap();
    let enc = dir.path().join("v2.zip.enc");
    let out = dir.path().join("v2.bin");
    let s = settings(65536, 2);

    write_v2_file(&enc, "pw", &s);
    decrypt_file(&enc, &out, "pw", &s).unwrap();

    assert_eq!(fs::read(&out).unwrap(), PLAINTEXT);
}

#[test]
fn a_file_larger_than_one_chunk_round_trips() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("big.bin");
    let enc = dir.path().join("big.bin.enc");
    let out = dir.path().join("big.out");

    let data: Vec<u8> = (0..(2 * 1024 * 1024 + 512 * 1024))
        .map(|i| u8::try_from(i % 251).unwrap_or(0))
        .collect();
    fs::write(&src, &data).unwrap();

    encrypt_file(&src, &enc, "pw", &settings(65536, 2)).unwrap();
    decrypt_file(&enc, &out, "pw", &settings(65536, 2)).unwrap();

    assert_eq!(fs::read(&out).unwrap(), data);
}

#[test]
fn an_empty_file_round_trips() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("empty.bin");
    let enc = dir.path().join("empty.bin.enc");
    let out = dir.path().join("empty.out");
    fs::write(&src, b"").unwrap();

    encrypt_file(&src, &enc, "pw", &settings(65536, 2)).unwrap();
    decrypt_file(&enc, &out, "pw", &settings(65536, 2)).unwrap();

    assert_eq!(fs::read(&out).unwrap(), b"");
}

#[test]
fn a_tampered_chunk_is_rejected() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    let out = dir.path().join("out.bin");
    fs::write(&src, PLAINTEXT).unwrap();

    let s = settings(65536, 2);
    encrypt_file(&src, &enc, "pw", &s).unwrap();

    let mut bytes = fs::read(&enc).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 0x01;
    fs::write(&enc, &bytes).unwrap();

    assert!(decrypt_file(&enc, &out, "pw", &s).is_err());
    assert!(!out.exists(), "No output should be written on failure...");
}

#[test]
fn removing_complete_chunks_or_appending_data_is_rejected() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    let out = dir.path().join("out.bin");
    fs::write(&src, vec![42; 2 * 1024 * 1024]).unwrap();
    let s = settings(8192, 1);
    encrypt_file(&src, &enc, "pw", &s).unwrap();
    let bytes = fs::read(&enc).unwrap();
    let chunk = 4 + 1024 * 1024 + 16;
    let mut missing = bytes[..45 + chunk].to_vec();
    missing.extend_from_slice(&bytes[45 + 2 * chunk..]);
    fs::write(&enc, missing).unwrap();
    assert!(decrypt_file(&enc, &out, "pw", &s).is_err());
    assert!(!out.exists());

    let mut trailing = bytes;
    trailing.extend_from_slice(b"extra");
    fs::write(&enc, trailing).unwrap();
    assert!(decrypt_file(&enc, &out, "pw", &s).is_err());
    assert!(!out.exists());
}

#[test]
fn a_truncated_file_is_rejected() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    let out = dir.path().join("out.bin");
    fs::write(&src, PLAINTEXT).unwrap();

    let s = settings(65536, 2);
    encrypt_file(&src, &enc, "pw", &s).unwrap();

    let bytes = fs::read(&enc).unwrap();
    fs::write(&enc, &bytes[..bytes.len() - 4]).unwrap();

    assert!(decrypt_file(&enc, &out, "pw", &s).is_err());
    assert!(!out.exists(), "No output should be written on failure...");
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

    let mut bytes = fs::read(&enc).unwrap();
    bytes[5..9].copy_from_slice(&u32::MAX.to_le_bytes());
    fs::write(&enc, &bytes).unwrap();

    let err = decrypt_file(&enc, &out, "pw", &s).unwrap_err();
    assert!(
        format!("{err:#}").contains("memory"),
        "Expected a memory range error, got: {err:#}"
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

#[test]
fn a_wrong_password_is_rejected() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("save.bin");
    let enc = dir.path().join("save.bin.enc");
    let out = dir.path().join("out.bin");
    fs::write(&src, PLAINTEXT).unwrap();

    let s = settings(65536, 2);
    encrypt_file(&src, &enc, "right", &s).unwrap();

    assert!(decrypt_file(&enc, &out, "wrong", &s).is_err());
    assert!(!out.exists(), "No output should be written on failure...");
}
