use std::fs;
use std::path::Path;

use pandora::backup::{delete, get_backup_dir, list_backups, prune, resolve_backup_path};
use pandora::cli::Launcher;
use pandora::config::{Config, EmulatorPaths};

fn temp_config(backup_dir: &Path) -> Config {
    Config {
        paths: EmulatorPaths {
            backup_dir: Some(backup_dir.to_path_buf()),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn get_backup_dir_creates_subdirectory() {
    let temp = tempfile::tempdir().unwrap();
    let config = temp_config(temp.path());
    let dir = get_backup_dir(&config, Launcher::Xemu, "EEPROM").unwrap();
    assert!(dir.exists());
    assert!(dir.to_string_lossy().contains("xemu"));
    assert!(dir.to_string_lossy().contains("EEPROM"));
}

#[test]
fn resolve_backup_path_prefers_encrypted() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("xemu/EEPROM");
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("20240115_120000.zip"), "").unwrap();
    fs::write(base.join("20240115_120000.zip.enc"), "").unwrap();

    let resolved = resolve_backup_path(&base, "20240115_120000").unwrap();
    assert_eq!(resolved.extension().and_then(|e| e.to_str()), Some("enc"));
}

#[test]
fn list_backups_skips_auto_entries_and_sorts_descending() {
    let dir = tempfile::tempdir().unwrap();
    let config = temp_config(dir.path());
    let base = get_backup_dir(&config, Launcher::Xemu, "EEPROM").unwrap();
    fs::write(base.join("20240118_120000.zip"), "1").unwrap();
    fs::write(base.join("20240115_120000.zip"), "2").unwrap();
    fs::write(base.join("auto_pre_restore_20240118_120000.zip"), "3").unwrap();
    fs::write(base.join("notes.txt"), "4").unwrap();

    let backups = list_backups(&config, Launcher::Xemu, "EEPROM").unwrap();
    assert_eq!(backups.len(), 2);
    assert_eq!(backups[0].id, "20240118_120000");
    assert_eq!(backups[1].id, "20240115_120000");
}

#[test]
fn prune_keeps_latest_by_id() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = temp_config(dir.path());
    config.backup.retention_count = Some(2);

    let base = get_backup_dir(&config, Launcher::Xemu, "EEPROM").unwrap();
    for id in [
        "20240115_120000",
        "20240116_120000",
        "20240117_120000",
        "20240118_120000",
    ] {
        fs::write(base.join(format!("{}.zip", id)), id).unwrap();
    }

    let removed = prune(&config, Launcher::Xemu, "EEPROM", 2, false).unwrap();
    assert_eq!(removed.len(), 2);
    assert!(removed.contains(&"20240115_120000".to_string()));
    assert!(removed.contains(&"20240116_120000".to_string()));

    let remaining = list_backups(&config, Launcher::Xemu, "EEPROM").unwrap();
    assert_eq!(remaining.len(), 2);
}

#[test]
fn delete_removes_plain_and_encrypted_backups() {
    let dir = tempfile::tempdir().unwrap();
    let config = temp_config(dir.path());
    let base = get_backup_dir(&config, Launcher::Xemu, "EEPROM").unwrap();
    fs::write(base.join("20240115_120000.zip"), "").unwrap();
    fs::write(base.join("20240116_120000.zip.enc"), "").unwrap();

    delete(&config, Launcher::Xemu, "EEPROM", "20240115_120000").unwrap();
    delete(&config, Launcher::Xemu, "EEPROM", "20240116_120000").unwrap();

    assert!(base.read_dir().unwrap().next().is_none());
}

#[test]
fn get_backup_dir_sanitizes_game_names() {
    let temp = tempfile::tempdir().unwrap();
    let config = temp_config(temp.path());
    let dir = get_backup_dir(&config, Launcher::Xemu, "Game/Game: Name").unwrap();
    assert_eq!(dir.file_name().unwrap(), "Game_Game_ Name");
    assert_eq!(dir.parent().unwrap().file_name().unwrap(), "xemu");
}

#[test]
fn get_backup_dir_keeps_normal_names() {
    let temp = tempfile::tempdir().unwrap();
    let config = temp_config(temp.path());
    let dir = get_backup_dir(&config, Launcher::Xemu, "Normal Name").unwrap();
    assert_eq!(dir.file_name().unwrap(), "Normal Name");
}
