use pandora::config::EncryptionSettings;
use pandora::crypto::{decrypt_file, encrypt_file, read_password};
use std::fs;
use tempfile::tempdir;

fn test_settings() -> EncryptionSettings {
    EncryptionSettings {
        argon_memory: 65536,
        argon_iterations: 2,
    }
}

#[test]
fn encrypt_decrypt_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let original = dir.path().join("save.sav");
    let encrypted = dir.path().join("save.sav.enc");
    let decrypted = dir.path().join("save_restored.sav");

    let original_data = b"\x00\x01\x02\x03SAVE\xFF\xFE";
    fs::write(&original, original_data).expect("Failed to write test file...");

    let settings = test_settings();

    let _size = encrypt_file(&original, &encrypted, "1password1", &settings)?;
    decrypt_file(&encrypted, &decrypted, "1password1", &settings)?;

    let restored = fs::read(&decrypted)?;
    assert_eq!(
        original_data[..],
        restored[..],
        "Decrypted data doesn't match original..."
    );

    let cipher = fs::read(&encrypted)?;
    assert_ne!(original_data[..], cipher[..], "File wasn't encrypted...");
    assert!(cipher.len() > 16);

    Ok(())
}

#[test]
fn wrong_password_fails_gracefully() {
    let dir = tempdir().unwrap();
    let original = dir.path().join("data.bin");
    let encrypted = dir.path().join("data.bin.enc");
    let output = dir.path().join("out.bin");

    fs::write(&original, "secret").unwrap();

    let settings = test_settings();

    encrypt_file(&original, &encrypted, "correct", &settings).unwrap();

    let result = decrypt_file(&encrypted, &output, "wrong", &settings);

    assert!(result.is_err(), "Should fail with wrong password...");
    assert!(
        !output.exists(),
        "Should not create output file on failure..."
    );
}

#[test]
fn read_password_uses_env_var_when_set() {
    unsafe { std::env::set_var("PANDORA_PASSWORD", "from_env") };
    let pass = read_password("Enter password").unwrap();
    assert_eq!(pass, "from_env");
}

#[test]
fn read_password_errors_when_env_var_is_empty() {
    unsafe { std::env::set_var("PANDORA_PASSWORD", "") };
    let result = read_password("Enter password");
    assert!(
        result.is_err(),
        "Should fail when PANDORA_PASSWORD is empty..."
    );
}
