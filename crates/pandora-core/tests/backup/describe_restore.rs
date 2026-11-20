use pandora_core::cli::Launcher;
use pandora_core::config::{Config, EmulatorPaths};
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
            backup_dir: Some(backup_dir),
            ..Default::default()
        },
        ..Default::default()
    };

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    let preview =
        pandora_core::backup::describe_restore(&config, Launcher::Xemu, "EEPROM", None, None)?;

    assert!(preview.archive.exists());
    assert_eq!(
        preview.archive.extension().and_then(|e| e.to_str()),
        Some("zip")
    );
    assert!(preview.entries.unwrap_or(0) > 0);
    assert!(!preview.encrypted);
    assert_eq!(
        preview.game.as_ref().map(|g| g.name.as_str()),
        Some("EEPROM")
    );
    assert!(preview.target.ends_with("eeprom.bin"));

    // The manifest says what went into the archive.
    let manifest = preview.manifest.expect("the backup has a manifest");
    assert_eq!(manifest.game, "EEPROM");
    assert!(manifest.save_path.ends_with("eeprom.bin"));

    Ok(())
}
