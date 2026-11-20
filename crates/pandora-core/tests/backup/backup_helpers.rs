use std::fs;
use std::path::Path;

use pandora_core::backup::{delete, get_backup_dir, list_backups, resolve_backup_path};
use pandora_core::cli::Launcher;
use pandora_core::config::{Config, EmulatorPaths};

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
fn game_names_are_made_safe_to_use_as_folder_names() {
    let temp = tempfile::tempdir().unwrap();
    let config = temp_config(temp.path());

    let dir = get_backup_dir(&config, Launcher::Xemu, "Game/Game: Name").unwrap();
    assert_eq!(dir.file_name().unwrap(), "Game_Game_ Name");
    assert_eq!(dir.parent().unwrap().file_name().unwrap(), "xemu");
}

#[test]
fn a_game_name_cannot_point_at_another_folder() {
    let temp = tempfile::tempdir().unwrap();
    let config = temp_config(temp.path());

    for (name, expected) in [(".", "_"), ("..", "__")] {
        let dir = get_backup_dir(&config, Launcher::Xemu, name).unwrap();
        assert_eq!(dir.file_name().unwrap(), expected);
        assert_eq!(dir.parent().unwrap().file_name().unwrap(), "xemu");
    }
}

#[test]
fn a_launcher_that_uses_ids_files_its_backups_under_the_id() {
    let temp = tempfile::tempdir().unwrap();
    let config = temp_config(temp.path());

    // New backups go into a folder named after the ID.
    let dir = get_backup_dir(&config, Launcher::Yuzu, "Switch_0100000000010000").unwrap();
    assert_eq!(dir.file_name().unwrap(), "0100000000010000");

    // The name that carries the ID leads to the same folder.
    let titled = get_backup_dir(&config, Launcher::Yuzu, "Zelda [0100000000010000]").unwrap();
    assert_eq!(dir, titled);
}

#[test]
fn backups_in_the_old_folder_are_still_found() {
    let temp = tempfile::tempdir().unwrap();
    let config = temp_config(temp.path());

    // A backup from before the folders were named after the ID.
    let old = temp.path().join("yuzu/Switch_0100000000010000");
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("20240115_120000.zip"), "old").unwrap();

    let backups = list_backups(&config, Launcher::Yuzu, "Switch_0100000000010000").unwrap();
    assert_eq!(backups.len(), 1, "the old backup is still listed");
    assert_eq!(backups[0].id, "20240115_120000");
}

#[test]
fn the_locked_copy_is_preferred_when_both_copies_exist() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("xemu/EEPROM");
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("20240115_120000.zip"), "").unwrap();
    fs::write(base.join("20240115_120000.zip.enc"), "").unwrap();

    let resolved = resolve_backup_path(&base, "20240115_120000").unwrap();
    assert_eq!(resolved.extension().and_then(|e| e.to_str()), Some("enc"));
}

#[test]
fn a_backup_id_cannot_point_outside_the_backup_folder() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("xemu/EEPROM");
    fs::create_dir_all(&base).unwrap();
    fs::write(dir.path().join("victim.zip"), "important").unwrap();

    for id in ["../../victim", "..\\..\\victim", "..", ""] {
        assert!(
            resolve_backup_path(&base, id).is_none(),
            "the id '{id}' was allowed through"
        );
    }
}

#[test]
fn safety_backups_and_other_files_are_not_listed() {
    let dir = tempfile::tempdir().unwrap();
    let config = temp_config(dir.path());
    let base = get_backup_dir(&config, Launcher::Xemu, "EEPROM").unwrap();
    fs::write(base.join("20240118_120000.zip"), "1").unwrap();
    fs::write(base.join("20240115_120000.zip"), "2").unwrap();
    fs::write(base.join("auto_pre_restore_20240118_120000.zip"), "3").unwrap();
    fs::write(base.join("notes.txt"), "4").unwrap();

    let backups = list_backups(&config, Launcher::Xemu, "EEPROM").unwrap();
    assert_eq!(
        backups.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(),
        ["20240118_120000", "20240115_120000"]
    );
}

#[test]
fn deleting_removes_both_copies_of_a_backup() {
    let dir = tempfile::tempdir().unwrap();
    let config = temp_config(dir.path());
    let base = get_backup_dir(&config, Launcher::Xemu, "EEPROM").unwrap();
    fs::write(base.join("20240115_120000.zip"), "").unwrap();
    fs::write(base.join("20240115_120000.zip.enc"), "").unwrap();

    delete(&config, Launcher::Xemu, "EEPROM", "20240115_120000").unwrap();

    assert!(base.read_dir().unwrap().next().is_none());
}

#[test]
fn a_backup_id_that_is_not_a_plain_name_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let config = temp_config(dir.path());
    let base = get_backup_dir(&config, Launcher::Xemu, "EEPROM").unwrap();
    fs::write(base.join("20240115_120000.zip"), "").unwrap();

    assert!(delete(&config, Launcher::Xemu, "EEPROM", "../20240115_120000").is_err());
    assert!(base.join("20240115_120000.zip").exists());
}
