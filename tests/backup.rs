use std::fs;

#[test]
fn test_backup_creates_zip_with_timestamp() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;

    let game_dir = temp.path().join("saves").join("TestGame");
    fs::create_dir_all(&game_dir)?;
    fs::write(game_dir.join("save1.sav"), "data1")?;
    fs::write(game_dir.join("save2.sav"), "data2")?;

    let backup_dir = temp.path().join("backups");
    fs::create_dir_all(&backup_dir)?;

    let zip_path = backup_dir.join("20240115_120000.zip");
    pandora::utils::zip_dir(&game_dir, &zip_path, 6, &[])?;

    assert!(zip_path.exists());

    let restore_dir = temp.path().join("restored");
    pandora::utils::unzip_file(&zip_path, &restore_dir)?;

    assert_eq!(fs::read_to_string(restore_dir.join("save1.sav"))?, "data1");
    assert_eq!(fs::read_to_string(restore_dir.join("save2.sav"))?, "data2");

    Ok(())
}

#[test]
fn test_encrypted_backup_workflow() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let game_dir = temp.path().join("game");
    fs::create_dir_all(&game_dir)?;
    fs::write(game_dir.join("data.bin"), "game data")?;

    let zip_path = temp.path().join("backup.zip");
    pandora::utils::zip_dir(&game_dir, &zip_path, 6, &[])?;

    let config = pandora::config::Config::load().unwrap_or_default();

    let enc_path = temp.path().join("backup.zip.enc");
    pandora::crypto::encrypt_file(&zip_path, &enc_path, "secure_pass", &config.encryption)?;

    let dec_path = temp.path().join("decrypted.zip");
    pandora::crypto::decrypt_file(&enc_path, &dec_path, "secure_pass", &config.encryption)?;

    let restored = temp.path().join("restored");
    pandora::utils::unzip_file(&dec_path, &restored)?;

    assert_eq!(fs::read_to_string(restored.join("data.bin"))?, "game data");

    Ok(())
}
