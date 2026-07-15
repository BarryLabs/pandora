use pandora::backup::prune;
use pandora::cli::Launcher;
use pandora::config::{BackupSettings, Config, EmulatorPaths};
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
        dir.join(format!("{}.zip.enc", id))
    } else {
        dir.join(format!("{}.zip", id))
    };
    fs::write(&path, id).unwrap();
}

#[test]
fn prune_removes_old_backups_respecting_retention() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let config = make_test_config(temp.path());

    create_backup_entry(
        temp.path(),
        Launcher::Yuzu,
        "Switch_0100000000010000",
        "20240115_120000",
        false,
    );
    create_backup_entry(
        temp.path(),
        Launcher::Yuzu,
        "Switch_0100000000010000",
        "20240116_120000",
        false,
    );
    create_backup_entry(
        temp.path(),
        Launcher::Yuzu,
        "Switch_0100000000010000",
        "20240117_120000",
        false,
    );
    create_backup_entry(
        temp.path(),
        Launcher::Yuzu,
        "Switch_0100000000010000",
        "20240118_120000",
        false,
    );

    let removed = prune(&config, Launcher::Yuzu, "Switch_0100000000010000", 2, false)?;

    assert_eq!(removed.len(), 2);
    assert!(removed.contains(&"20240115_120000".to_string()));
    assert!(removed.contains(&"20240116_120000".to_string()));

    let remaining =
        pandora::backup::list_backups(&config, Launcher::Yuzu, "Switch_0100000000010000")?;
    assert_eq!(remaining.len(), 2);

    Ok(())
}

#[test]
fn prune_dry_run_does_not_delete_anything() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let config = make_test_config(temp.path());

    create_backup_entry(
        temp.path(),
        Launcher::Yuzu,
        "Switch_0100000000010000",
        "20240115_120000",
        false,
    );
    create_backup_entry(
        temp.path(),
        Launcher::Yuzu,
        "Switch_0100000000010000",
        "20240116_120000",
        false,
    );
    create_backup_entry(
        temp.path(),
        Launcher::Yuzu,
        "Switch_0100000000010000",
        "20240117_120000",
        false,
    );

    let removed = prune(&config, Launcher::Yuzu, "Switch_0100000000010000", 1, true)?;

    assert_eq!(removed.len(), 2);

    let remaining =
        pandora::backup::list_backups(&config, Launcher::Yuzu, "Switch_0100000000010000")?;
    assert_eq!(remaining.len(), 3);

    Ok(())
}
