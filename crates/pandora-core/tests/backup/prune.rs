use pandora_core::backup::prune;
use pandora_core::cli::Launcher;
use pandora_core::config::{BackupSettings, Config, EmulatorPaths};
use std::fs;

fn make_test_config(backup_dir: &std::path::Path) -> Config {
    Config {
        paths: EmulatorPaths {
            backup_dir: Some(backup_dir.to_path_buf()),
            ..Default::default()
        },
        backup: BackupSettings {
            retention_count: Some(2),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn create_backup_entry(
    backup_dir: &std::path::Path,
    launcher: Launcher,
    game: &str,
    id: &str,
    encrypted: bool,
) {
    let dir = backup_dir.join(launcher.to_string()).join(game);
    fs::create_dir_all(&dir).unwrap();
    let path = if encrypted {
        dir.join(format!("{id}.zip.enc"))
    } else {
        dir.join(format!("{id}.zip"))
    };
    fs::write(&path, id).unwrap();
}

#[test]
fn prune_removes_old_backups_respecting_retention() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let config = make_test_config(temp.path());

    for id in [
        "20240115_120000",
        "20240116_120000",
        "20240117_120000",
        "20240118_120000",
    ] {
        create_backup_entry(temp.path(), Launcher::Xemu, "EEPROM", id, false);
    }

    let removed = prune(&config, Launcher::Xemu, "EEPROM", 2, false)?;

    assert_eq!(removed.len(), 2);
    assert!(removed.contains(&"20240115_120000".to_string()));
    assert!(removed.contains(&"20240116_120000".to_string()));

    let remaining = pandora_core::backup::list_backups(&config, Launcher::Xemu, "EEPROM")?;
    assert_eq!(remaining.len(), 2);

    Ok(())
}

#[test]
fn prune_dry_run_does_not_delete_anything() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let config = make_test_config(temp.path());

    for id in ["20240115_120000", "20240116_120000", "20240117_120000"] {
        create_backup_entry(temp.path(), Launcher::Xemu, "EEPROM", id, false);
    }

    let removed = prune(&config, Launcher::Xemu, "EEPROM", 1, true)?;

    assert_eq!(removed.len(), 2);

    let remaining = pandora_core::backup::list_backups(&config, Launcher::Xemu, "EEPROM")?;
    assert_eq!(remaining.len(), 3);

    Ok(())
}

#[test]
fn a_backup_that_exists_plaintext_and_encrypted_counts_once() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let config = make_test_config(temp.path());

    // The same backup, kept both as plaintext and as an encrypted copy.
    create_backup_entry(
        temp.path(),
        Launcher::Xemu,
        "EEPROM",
        "20240115_120000",
        false,
    );
    create_backup_entry(
        temp.path(),
        Launcher::Xemu,
        "EEPROM",
        "20240115_120000",
        true,
    );
    create_backup_entry(
        temp.path(),
        Launcher::Xemu,
        "EEPROM",
        "20240116_120000",
        false,
    );

    let backups = pandora_core::backup::list_backups(&config, Launcher::Xemu, "EEPROM")?;
    assert_eq!(backups.len(), 2, "One logical backup per id...");
    assert!(
        backups.iter().any(|b| b.encrypted),
        "The encrypted copy is the canonical one..."
    );

    // With a retention of one, the older backup goes away entirely.
    let removed = prune(&config, Launcher::Xemu, "EEPROM", 1, false)?;
    assert_eq!(removed, vec!["20240115_120000".to_string()]);

    let dir = temp.path().join("xemu").join("EEPROM");
    assert!(!dir.join("20240115_120000.zip").exists());
    assert!(!dir.join("20240115_120000.zip.enc").exists());

    Ok(())
}
