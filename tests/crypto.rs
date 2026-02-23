use pandora::crypto::{decrypt_file, encrypt_file, encrypted_path};
use std::fs;
use tempfile::tempdir;

fn write_file(path: &std::path::Path, content: &[u8]) {
    fs::write(path, content).expect("Failed to write test file...");
}

#[test]
fn encrypt_decrypt_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let original = dir.path().join("save.sav");
    let encrypted = dir.path().join("save.sav.enc");
    let decrypted = dir.path().join("save_restored.sav");

    let original_data = b"\x00\x01\x02\x03SAVE\xFF\xFE";
    write_file(&original, original_data);

    encrypt_file(&original, &encrypted, "1password1")?;
    decrypt_file(&encrypted, &decrypted, "1password1")?;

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
    encrypt_file(&original, &encrypted, "correct").unwrap();

    let result = decrypt_file(&encrypted, &output, "wrong");

    assert!(result.is_err(), "Should fail with wrong password...");
    assert!(
        !output.exists(),
        "Should not create output file on failure..."
    );
}

#[test]
fn encrypted_path_generation() {
    let path = std::path::Path::new("/home/user/save.zip");
    let enc = encrypted_path(path);

    assert_eq!(enc.file_name().unwrap(), "save.zip.enc");
    assert_eq!(enc.parent().unwrap(), std::path::Path::new("/home/user"));
}
