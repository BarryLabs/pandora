use chrono::TimeZone;
use pandora_core::backup::archive;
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

/// The archive keeps the time each file was changed.
#[test]
fn an_archive_keeps_the_time_of_each_file() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let before = fs::metadata(&save)?.modified()?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;

    let time = archive_time(&archive, "eeprom.bin")?;
    let difference = time
        .duration_since(before)
        .unwrap_or_else(|_| before.duration_since(time).unwrap());

    // The zip format keeps the time to the nearest two seconds.
    assert!(
        difference.as_secs() <= 2,
        "the archive says {time:?}, but the file was changed at {before:?}"
    );

    Ok(())
}

/// The time an archive keeps for one of its files.
fn archive_time(archive: &std::path::Path, name: &str) -> anyhow::Result<std::time::SystemTime> {
    let file = fs::File::open(archive)?;
    let mut zip = zip::ZipArchive::new(file)?;

    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        if entry.name()? != name {
            continue;
        }

        let date = entry.last_modified().expect("the entry has a time");
        let local = chrono::Local
            .with_ymd_and_hms(
                i32::from(date.year()),
                u32::from(date.month()),
                u32::from(date.day()),
                u32::from(date.hour()),
                u32::from(date.minute()),
                u32::from(date.second()),
            )
            .single()
            .expect("the time is a real one");

        return Ok(local.into());
    }

    anyhow::bail!("the archive has no file called {name}");
}

/// A restored file keeps the time it was changed.
#[test]
fn a_restored_file_keeps_its_time() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("eeprom.bin");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let before = fs::metadata(&save)?.modified()?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "EEPROM", None, false, false, None)?;
    fs::write(&save, "changed")?;
    pandora_core::backup::restore(&config, Launcher::Xemu, "EEPROM", None, false, None)?;

    let after = fs::metadata(&save)?.modified()?;
    let difference = after
        .duration_since(before)
        .unwrap_or_else(|_| before.duration_since(after).unwrap());

    assert!(
        difference.as_secs() <= 2,
        "the restored file says {after:?}, but it was changed at {before:?}"
    );

    Ok(())
}

/// The archive says what it holds, without repeating the whole listing.
#[test]
fn the_archive_lists_its_files_without_the_manifest() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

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

    let archive =
        pandora_core::backup::backup(&config, Launcher::Mame, "somgame", None, false, false, None)?;

    let entries = archive::list_entries(&archive)?;
    let mut names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    names.sort_unstable();

    assert_eq!(names, vec!["one.dat", "two.dat"]);

    Ok(())
}
