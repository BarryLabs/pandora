use pandora_core::backup::manifest;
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
fn an_unsupported_manifest_version_is_refused() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let archive = temp.path().join("backup.zip");
    let file = std::fs::File::create(&archive)?;
    let mut zip = zip::ZipWriter::new(file);
    zip.start_file(
        pandora_core::backup::manifest::MANIFEST_NAME,
        zip::write::SimpleFileOptions::default(),
    )?;
    std::io::Write::write_all(
        &mut zip,
        br#"{"version":999,"launcher":"xemu","game":"EEPROM","game_id":null,"save_path":"/tmp/save","created":"2024-01-01T00:00:00Z","game_files":null,"pandora_version":"0.0.0"}"#,
    )?;
    zip.finish()?;

    let error = pandora_core::backup::manifest::read(&archive).unwrap_err();
    assert!(format!("{error:#}").contains("Unsupported manifest version 999"));

    Ok(())
}

#[test]
fn a_backup_says_what_went_into_it() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    let manifest = manifest::read(&archive)?.expect("the backup has a manifest");
    assert_eq!(manifest.game, "EEPROM");
    assert_eq!(manifest.launcher, "xemu");
    assert!(manifest.save_path.ends_with("eeprom.bin"));

    // The archive says what it holds, without repeating the whole listing.
    let entries = pandora_core::backup::archive::list_entries(&archive)?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "eeprom.bin");
    assert_eq!(entries[0].size, 4);

    Ok(())
}

#[test]
fn the_manifest_is_not_restored_into_the_save_folder() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;
    pandora_core::backup::restore(&config, Launcher::Xemu, "EEPROM", None, false, None)?;

    let names: Vec<String> = fs::read_dir(save.parent().unwrap())?
        .filter_map(std::result::Result::ok)
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();

    assert_eq!(names, vec!["eeprom.bin".to_string()]);

    Ok(())
}

#[test]
fn a_backup_can_be_restored_where_the_game_is_not_installed() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    // The saves live under the home folder, as they do for a real install.
    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("no home folder"))?;
    let temp = tempfile::tempdir_in(&home)?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    // The game is gone now, but the backup says where its saves were.
    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;

    pandora_core::backup::restore(&config, Launcher::Xemu, "EEPROM", None, false, None)?;

    assert_eq!(fs::read_to_string(&save)?, "save");

    Ok(())
}

#[test]
fn a_backup_cannot_choose_a_destination_outside_home() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    // The saves are outside the home folder. A restore on a machine that does
    // not have the game must not write there on the strength of the archive.
    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;
    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;

    let err = pandora_core::backup::restore(&config, Launcher::Xemu, "EEPROM", None, false, None)
        .expect_err("a destination outside home must be refused");
    assert!(err.to_string().contains("outside your home folder"));
    assert!(!save.exists(), "nothing was written outside home");

    // An explicit destination is still the user's choice, and still works.
    let chosen = temp.path().join("chosen");
    pandora_core::backup::restore_to(
        &config,
        Launcher::Xemu,
        "EEPROM",
        None,
        false,
        None,
        Some(&chosen),
    )?;
    assert!(chosen.exists());

    Ok(())
}

#[test]
fn a_backup_can_be_put_somewhere_else() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    let target = temp.path().join("elsewhere");
    pandora_core::backup::restore_to(
        &config,
        Launcher::Xemu,
        "EEPROM",
        None,
        false,
        None,
        Some(&target),
    )?;

    assert_eq!(fs::read_to_string(target.join("eeprom.bin"))?, "save");

    Ok(())
}

#[test]
fn the_changes_since_the_last_backup_are_worked_out() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("MAME_PATH") };

    let temp = tempfile::tempdir()?;
    let config = Config {
        paths: EmulatorPaths {
            mame: Some(temp.path().join("mame")),
            backup_dir: Some(temp.path().join("backups")),
            ..Default::default()
        },
        ..Default::default()
    };

    let save_dir = config.paths.mame.as_ref().unwrap().join("nvram/somgame");
    fs::create_dir_all(&save_dir)?;
    fs::write(save_dir.join("one.dat"), "one")?;
    fs::write(save_dir.join("two.dat"), "two")?;

    pandora_core::backup::backup(&config, Launcher::Mame, "somgame", None, false, false, None)?;

    // Change one file, remove one, and add one.
    fs::write(save_dir.join("one.dat"), "one changed")?;
    fs::remove_file(save_dir.join("two.dat"))?;
    fs::write(save_dir.join("three.dat"), "three")?;

    let difference =
        pandora_core::backup::diff_since_last_backup(&config, Launcher::Mame, "somgame")?;

    assert_eq!(difference.changed, vec!["one.dat".to_string()]);
    assert_eq!(difference.removed, vec!["two.dat".to_string()]);
    assert_eq!(difference.added, vec!["three.dat".to_string()]);
    assert!(!difference.is_empty());

    Ok(())
}

#[test]
fn backups_are_checked_against_their_checksum() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    let checks =
        pandora_core::backup::verify_backups(&config, Some(Launcher::Xemu), Some("EEPROM"))?;
    assert_eq!(checks.len(), 1);
    assert_eq!(
        checks[0].status,
        pandora_core::backup::integrity::ChecksumStatus::Valid
    );

    // Break the archive.
    fs::write(&archive, "not a zip")?;

    let checks =
        pandora_core::backup::verify_backups(&config, Some(Launcher::Xemu), Some("EEPROM"))?;
    assert_eq!(
        checks[0].status,
        pandora_core::backup::integrity::ChecksumStatus::Mismatch
    );

    Ok(())
}

#[test]
fn a_deleted_backup_can_be_put_back() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    let backups = pandora_core::backup::list_backups(&config, Launcher::Xemu, "EEPROM")?;
    let id = backups[0].id.clone();

    pandora_core::backup::trash_backup(&config, Launcher::Xemu, "EEPROM", &id)?;
    assert!(pandora_core::backup::list_backups(&config, Launcher::Xemu, "EEPROM")?.is_empty());

    let file = format!("{id}.zip");
    pandora_core::backup::untrash_backup(&config, Launcher::Xemu, "EEPROM", &file)?;
    assert_eq!(
        pandora_core::backup::list_backups(&config, Launcher::Xemu, "EEPROM")?.len(),
        1
    );

    Ok(())
}

#[test]
fn every_backup_can_be_packed_up_and_brought_back() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    let packed = temp.path().join("all.zip");
    pandora_core::backup::export(&config, &packed)?;

    // A fresh place to put them.
    let other = Config {
        paths: EmulatorPaths {
            backup_dir: Some(temp.path().join("other")),
            ..Default::default()
        },
        ..Default::default()
    };

    let count = pandora_core::backup::import(&other, &packed)?;
    assert!(count > 0);
    assert_eq!(
        pandora_core::backup::list_backups(&other, Launcher::Xemu, "EEPROM")?.len(),
        1
    );

    Ok(())
}

#[test]
#[cfg(unix)]
fn exported_and_imported_backups_are_private() -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    let packed = temp.path().join("all.zip");
    pandora_core::backup::export(&config, &packed)?;
    assert_eq!(fs::metadata(&packed)?.permissions().mode() & 0o777, 0o600);

    let other = Config {
        paths: EmulatorPaths {
            backup_dir: Some(temp.path().join("other")),
            ..Default::default()
        },
        ..Default::default()
    };
    pandora_core::backup::import(&other, &packed)?;

    let backups = pandora_core::backup::list_backups(&other, Launcher::Xemu, "EEPROM")?;
    let imported = other
        .paths
        .backup_dir
        .unwrap()
        .join("xemu/EEPROM")
        .join(format!("{}.zip", backups[0].id));
    assert_eq!(fs::metadata(imported)?.permissions().mode() & 0o777, 0o600);

    Ok(())
}

#[test]
#[cfg(unix)]
fn import_refuses_a_symlinked_destination_outside_the_backup_folder() -> anyhow::Result<()> {
    use std::os::unix::fs::symlink;

    let temp = tempfile::tempdir()?;
    let backup_root = temp.path().join("backups");
    let outside = temp.path().join("outside");
    fs::create_dir_all(&backup_root)?;
    fs::create_dir_all(&outside)?;
    symlink(&outside, backup_root.join("linked"))?;

    let archive = temp.path().join("import.zip");
    let file = fs::File::create(&archive)?;
    let mut zip = zip::ZipWriter::new(file);
    zip.start_file(
        "linked/important.zip",
        zip::write::SimpleFileOptions::default(),
    )?;
    std::io::Write::write_all(&mut zip, b"important")?;
    zip.finish()?;

    let config = Config {
        paths: EmulatorPaths {
            backup_dir: Some(backup_root),
            ..Default::default()
        },
        ..Default::default()
    };
    let error = pandora_core::backup::import(&config, &archive).unwrap_err();
    assert!(format!("{error:#}").contains("leaves the backup folder"));
    assert!(!outside.join("important.zip").exists());

    Ok(())
}

#[test]
fn the_games_with_backups_are_found_even_when_they_are_not_installed() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    // The game is gone.
    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;

    let games = pandora_core::backup::games_with_backups(&config)?;
    assert_eq!(games, vec![(Launcher::Xemu, "EEPROM".to_string())]);

    Ok(())
}

#[test]
fn a_backup_restores_to_this_machine_even_when_the_recorded_path_is_from_another()
-> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    // The save lives under the home folder, so the backup records an anchor.
    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("no home folder"))?;
    let temp = tempfile::tempdir_in(&home)?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;
    assert!(
        pandora_core::backup::manifest::read(&archive)?
            .unwrap()
            .location
            .is_some(),
        "the manifest records an anchored location"
    );

    // Pretend the archive came from another machine: a different username in
    // the recorded absolute path. The anchor is still the local home.
    rewrite_manifest_save_path(&archive, "/home/someone-else/.local/share/xemu/xemu")?;

    // The game is not installed here, so the archive chooses the destination.
    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;
    pandora_core::backup::restore(&config, Launcher::Xemu, "EEPROM", None, false, None)?;

    assert_eq!(
        fs::read_to_string(&save)?,
        "save",
        "restored into the local home"
    );
    Ok(())
}

/// Replace the absolute save path inside an archive's manifest, leaving the
/// anchored location alone. Used to imitate an archive from another machine.
fn rewrite_manifest_save_path(archive: &std::path::Path, new_path: &str) -> anyhow::Result<()> {
    let mut manifest = pandora_core::backup::manifest::read(archive)?.expect("manifest");
    manifest.save_path = std::path::PathBuf::from(new_path);
    write_manifest(archive, &manifest)
}

#[test]
fn an_old_manifest_without_a_location_still_restores_from_its_path() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("no home folder"))?;
    let temp = tempfile::tempdir_in(&home)?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    // Strip the anchored location, as a manifest from before it existed would be.
    let mut manifest = pandora_core::backup::manifest::read(&archive)?.expect("manifest");
    manifest.location = None;
    write_manifest(&archive, &manifest)?;

    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;
    pandora_core::backup::restore(&config, Launcher::Xemu, "EEPROM", None, false, None)?;

    assert_eq!(fs::read_to_string(&save)?, "save");
    Ok(())
}

/// Write a manifest into an archive in place of the existing one, then refresh
/// the checksum so the archive still verifies.
fn write_manifest(
    archive: &std::path::Path,
    manifest: &pandora_core::backup::manifest::Manifest,
) -> anyhow::Result<()> {
    let text = serde_json::to_string_pretty(manifest)?;
    let mut rebuilt = Vec::new();
    {
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(&mut rebuilt));
        let options = zip::write::SimpleFileOptions::default();
        let mut input = zip::ZipArchive::new(std::fs::File::open(archive)?)?;
        for i in 0..input.len() {
            let mut entry = input.by_index(i)?;
            let name = entry.name()?.to_string();
            if entry.is_dir() {
                out.add_directory(name, options)?;
            } else if name == pandora_core::backup::manifest::MANIFEST_NAME {
                out.start_file(name, options)?;
                std::io::Write::write_all(&mut out, text.as_bytes())?;
            } else {
                out.start_file(name, options)?;
                std::io::copy(&mut entry, &mut out)?;
            }
        }
        out.finish()?;
    }
    std::fs::write(archive, rebuilt)?;
    pandora_core::backup::integrity::write_checksum(archive)?;
    Ok(())
}
