use pandora::cli::Launcher;
use pandora::config::{Config, EmulatorPaths};
use std::fs;

#[test]
fn describe_restore_returns_archive_details() -> anyhow::Result<()> {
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

    pandora::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    let (archive, file_count, is_encrypted, target) =
        pandora::backup::describe_restore(&config, Launcher::Xemu, "EEPROM", None)?;

    assert!(archive.exists());
    assert_eq!(archive.extension().and_then(|e| e.to_str()), Some("zip"));
    assert!(file_count > 0);
    assert!(!is_encrypted);
    assert_eq!(target.name, "EEPROM");

    Ok(())
}
