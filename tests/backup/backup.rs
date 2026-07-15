use pandora::cli::Launcher;
use pandora::config::{Config, EmulatorPaths};
use std::fs;

#[test]
fn test_zip_dir_roundtrip_restores_files() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;

    let game_dir = temp.path().join("saves").join("TestGame");
    fs::create_dir_all(&game_dir)?;
    fs::write(game_dir.join("save1.sav"), "data1")?;
    fs::write(game_dir.join("save2.sav"), "data2")?;

    let backup_dir = temp.path().join("backups");
    fs::create_dir_all(&backup_dir)?;

    let zip_path = backup_dir.join("20240115_120000.zip");
    pandora::backup::archive::zip_dir(&game_dir, &zip_path, 6, &[])?;

    assert!(zip_path.exists());

    let restore_dir = temp.path().join("restored");
    pandora::backup::archive::unzip_file(&zip_path, &restore_dir)?;

    assert_eq!(fs::read_to_string(restore_dir.join("save1.sav"))?, "data1");
    assert_eq!(fs::read_to_string(restore_dir.join("save2.sav"))?, "data2");

    Ok(())
}

#[test]
fn test_backup_api_creates_timestamped_zip() -> anyhow::Result<()> {
    // Prevent an environment override from redirecting discovery outside the temp dir.
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let xemu_dir = temp.path().join("xemu");
    fs::create_dir_all(&xemu_dir)?;
    fs::write(xemu_dir.join("eeprom.bin"), "save")?;

    let backup_dir = temp.path().join("backups");
    let config = Config {
        paths: EmulatorPaths {
            xemu: Some(xemu_dir),
            backup_dir: Some(backup_dir.clone()),
            ..Default::default()
        },
        ..Default::default()
    };

    let archive =
        pandora::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    assert!(archive.exists());
    let expected_dir = backup_dir.join("xemu").join("EEPROM");
    assert_eq!(archive.parent(), Some(expected_dir.as_path()));

    let name = archive.file_name().unwrap().to_string_lossy();
    assert!(name.ends_with(".zip"));
    // %Y%m%d_%H%M%S.zip => 8 + 1 + 6 + 4 = 19 chars
    assert_eq!(name.len(), 19);
    assert_eq!(name.as_bytes()[8], b'_');

    Ok(())
}

#[test]
fn test_encrypted_backup_workflow() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let game_dir = temp.path().join("game");
    fs::create_dir_all(&game_dir)?;
    fs::write(game_dir.join("data.bin"), "game data")?;

    let zip_path = temp.path().join("backup.zip");
    pandora::backup::archive::zip_dir(&game_dir, &zip_path, 6, &[])?;

    let config = pandora::config::Config::load().unwrap_or_default();

    let enc_path = temp.path().join("backup.zip.enc");
    pandora::backup::crypto::encrypt_file(&zip_path, &enc_path, "secure_pass", &config.encryption)?;

    let dec_path = temp.path().join("decrypted.zip");
    pandora::backup::crypto::decrypt_file(&enc_path, &dec_path, "secure_pass", &config.encryption)?;

    let restored = temp.path().join("restored");
    pandora::backup::archive::unzip_file(&dec_path, &restored)?;

    assert_eq!(fs::read_to_string(restored.join("data.bin"))?, "game data");

    Ok(())
}

#[test]
fn test_backup_restore_roundtrip_through_backup_api() -> anyhow::Result<()> {
    // Ensure overriding env vars don't redirect discovery outside the temp dir.
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;

    let xemu_dir = temp.path().join("xemu");
    fs::create_dir_all(&xemu_dir)?;
    let save_root = xemu_dir.join("eeprom.bin");
    fs::write(&save_root, "original save")?;

    let backup_dir = temp.path().join("backups");

    let config = Config {
        paths: EmulatorPaths {
            xemu: Some(xemu_dir),
            backup_dir: Some(backup_dir.clone()),
            ..Default::default()
        },
        ..Default::default()
    };

    let archive =
        pandora::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    assert!(archive.exists());
    assert_eq!(archive.extension().and_then(|e| e.to_str()), Some("zip"));

    // Modify the "live" save so we can verify restore actually writes data back.
    fs::write(&save_root, "modified save")?;

    pandora::backup::restore(&config, Launcher::Xemu, "EEPROM", None, false, None)?;

    assert_eq!(fs::read_to_string(&save_root)?, "original save");

    Ok(())
}

#[test]
fn test_delete_backup_removes_backup_file() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let config = Config {
        paths: EmulatorPaths {
            backup_dir: Some(temp.path().join("backups")),
            ..Default::default()
        },
        ..Default::default()
    };

    let backup_dir = temp.path().join("backups/xemu/EEPROM");
    fs::create_dir_all(&backup_dir)?;
    let backup_file = backup_dir.join("20240115_120000.zip");
    fs::write(&backup_file, "fake zip")?;

    pandora::backup::delete(&config, Launcher::Xemu, "EEPROM", "20240115_120000")?;

    assert!(!backup_file.exists());

    Ok(())
}
