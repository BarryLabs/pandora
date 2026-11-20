use pandora_core::cli::Launcher;
use pandora_core::config::{Config, EmulatorPaths};
use std::fs;

fn xemu_config(root: &std::path::Path) -> Config {
    Config {
        paths: EmulatorPaths {
            xemu: Some(root.join("xemu")),
            backup_dir: Some(root.join("backups")),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn backup_writes_a_timestamped_archive_in_the_game_folder() -> anyhow::Result<()> {
    // Stop an environment override from redirecting discovery elsewhere.
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    fs::create_dir_all(config.paths.xemu.as_ref().unwrap())?;
    fs::write(
        config.paths.xemu.as_ref().unwrap().join("eeprom.bin"),
        "save",
    )?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    assert_eq!(
        archive.parent(),
        Some(
            config
                .paths
                .backup_dir
                .as_ref()
                .unwrap()
                .join("xemu/EEPROM")
                .as_path()
        )
    );

    let name = archive.file_name().unwrap().to_string_lossy().to_string();
    assert_eq!(
        std::path::Path::new(&name)
            .extension()
            .and_then(|e| e.to_str()),
        Some("zip")
    );
    assert_eq!(name.len(), 19, "expected YYYYMMDD_HHMMSS.zip, got {name}");

    Ok(())
}

#[test]
fn backup_and_restore_return_the_save_to_its_original_contents() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "original save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;
    fs::write(&save, "modified save")?;

    pandora_core::backup::restore(&config, Launcher::Xemu, "EEPROM", None, false, None)?;

    assert_eq!(fs::read_to_string(&save)?, "original save");

    Ok(())
}

/// Two backups made in the same second must not overwrite each other.
#[test]
fn two_backups_in_the_same_second_do_not_overwrite_each_other() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "one")?;

    let first =
        pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;
    fs::write(&save, "two")?;
    let second =
        pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    assert_ne!(first, second, "the second backup wrote over the first");
    assert_eq!(
        pandora_core::backup::list_backups(&config, Launcher::Xemu, "EEPROM")?.len(),
        2
    );

    Ok(())
}

/// The newest backup is the one that was made last.
#[test]
fn the_newest_backup_is_the_one_made_last() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "one")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;
    fs::write(&save, "two")?;
    let second =
        pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    pandora_core::backup::restore(&config, Launcher::Xemu, "EEPROM", None, false, None)?;

    assert_eq!(
        fs::read_to_string(&save)?,
        "two",
        "the newest backup should have been restored"
    );
    assert!(second.exists());

    Ok(())
}
