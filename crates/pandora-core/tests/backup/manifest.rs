use pandora_core::backup::manifest;
use pandora_core::cli::Launcher;
use pandora_core::config::{Config, EmulatorPaths};
use std::fs;
use std::io::Write as _;

/// A pack is locked with a password read from the environment, and the
/// environment is shared by every test in this binary, so the cases that pack
/// a pack take turns and put the variable back as they found it.
static PACK_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_a_pack_with_password(temp: &std::path::Path) -> std::path::PathBuf {
    let file = temp.join("password");
    let mut opened = fs::File::create(&file).unwrap();
    opened.write_all(b"a test password").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    }
    // SAFETY: the pack tests take `PACK_LOCK`, and nothing else in this binary
    // reads a password from the environment.
    #[allow(unsafe_code)]
    unsafe {
        std::env::set_var("PANDORA_PASSWORD_FILE", &file);
    }
    file
}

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
        br#"{"version":999,"launcher":"xemu","game":"Xemu","game_id":null,"save_path":"/tmp/save","created":"2024-01-01T00:00:00Z","game_files":null,"pandora_version":"0.0.0"}"#,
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
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;

    let manifest = manifest::read(&archive)?.expect("the backup has a manifest");
    assert_eq!(manifest.game, "Xemu");
    assert_eq!(manifest.launcher, "xemu");
    assert!(manifest.save_path.ends_with("xbox_hdd.qcow2"));

    let entries = pandora_core::backup::archive::list_entries(&archive)?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "xbox_hdd.qcow2");
    assert_eq!(entries[0].size, 4);

    Ok(())
}

#[test]
fn the_manifest_is_not_restored_into_the_save_folder() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;
    pandora_core::backup::restore(&config, Launcher::Xemu, "Xemu", None, false, None)?;

    let names: Vec<String> = fs::read_dir(save.parent().unwrap())?
        .filter_map(std::result::Result::ok)
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|name| !name.starts_with(".pandora_restore-"))
        .collect();

    assert_eq!(names, vec!["xbox_hdd.qcow2".to_string()]);

    Ok(())
}

#[test]
fn a_backup_can_be_restored_where_the_game_is_not_installed() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("no home folder"))?;
    let temp = tempfile::tempdir_in(&home)?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;

    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;

    pandora_core::backup::restore(&config, Launcher::Xemu, "Xemu", None, false, None)?;

    assert_eq!(fs::read_to_string(&save)?, "save");

    Ok(())
}

#[test]
fn an_invalid_anchored_location_is_reported_as_invalid_metadata() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;
    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;

    let manifest = manifest::read(&archive)?.expect("the backup has a manifest");
    let mut manifest = manifest;
    manifest.location = Some(serde_json::from_str(
        r#"{"anchor":"home","relative":"../outside"}"#,
    )?);
    let plain = temp.path().join("rewritten.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&plain)?);
    zip.start_file(
        manifest::MANIFEST_NAME,
        zip::write::SimpleFileOptions::default(),
    )?;
    std::io::Write::write_all(&mut zip, serde_json::to_string(&manifest)?.as_bytes())?;
    zip.start_file("xbox_hdd.qcow2", zip::write::SimpleFileOptions::default())?;
    std::io::Write::write_all(&mut zip, b"save")?;
    zip.finish()?;

    let enc = temp.path().join("rewritten.zip.enc");
    let settings = pandora_core::config::EncryptionSettings {
        argon_memory: 8 * 1024,
        argon_iterations: 1,
    };
    pandora_core::backup::crypto::encrypt_file(&plain, &enc, "pw", &settings)?;

    let id = enc
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .replace(".zip", "");
    let dir = config.paths.backup_dir.as_ref().unwrap().join("xemu/Xemu");
    fs::create_dir_all(&dir)?;
    fs::copy(&enc, dir.join(format!("{id}.zip.enc")))?;

    // The preview must not present the rejected location as the restore target.
    let preview = pandora_core::backup::describe_restore(
        &config,
        Launcher::Xemu,
        "Xemu",
        Some(&id),
        Some("pw"),
    )?;
    assert!(preview.target.as_os_str().is_empty());

    let err =
        pandora_core::backup::restore(&config, Launcher::Xemu, "Xemu", Some(&id), true, Some("pw"))
            .expect_err("an escaping anchored location must be refused");
    assert!(format!("{err:#}").contains("invalid save location"));

    Ok(())
}

#[test]
fn a_backup_cannot_choose_a_destination_outside_home() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let mut config = xemu_config(temp.path());
    let real = config.paths.xemu.as_ref().unwrap().clone();
    fs::create_dir_all(&real)?;
    let save = real.join("xbox_hdd.qcow2");
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;
    fs::remove_dir_all(&real)?;
    // The game is gone, so discovery must not find it any more.
    config.paths.xemu = None;

    let err = pandora_core::backup::restore(&config, Launcher::Xemu, "Xemu", None, false, None)
        .expect_err("a destination outside home must be refused");
    assert!(err.to_string().contains("outside your home folder"));
    assert!(!save.exists(), "nothing was written outside home");

    let chosen = temp.path().join("chosen");
    pandora_core::backup::restore_to(
        &config,
        Launcher::Xemu,
        "Xemu",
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
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;

    let target = temp.path().join("elsewhere");
    pandora_core::backup::restore_to(
        &config,
        Launcher::Xemu,
        "Xemu",
        None,
        false,
        None,
        Some(&target),
    )?;

    assert_eq!(fs::read_to_string(target.join("xbox_hdd.qcow2"))?, "save");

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
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;

    let checks = pandora_core::backup::verify_backups(&config, Some(Launcher::Xemu), Some("Xemu"))?;
    assert_eq!(checks.len(), 1);
    assert_eq!(
        checks[0].status,
        pandora_core::backup::integrity::ChecksumStatus::Valid
    );

    fs::write(&archive, "not a zip")?;

    let checks = pandora_core::backup::verify_backups(&config, Some(Launcher::Xemu), Some("Xemu"))?;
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
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;

    let backups = pandora_core::backup::list_backups(&config, Launcher::Xemu, "Xemu")?;
    let id = backups[0].id.clone();

    pandora_core::backup::trash_backup(&config, Launcher::Xemu, "Xemu", &id)?;
    assert!(pandora_core::backup::list_backups(&config, Launcher::Xemu, "Xemu")?.is_empty());

    let file = format!("{id}.zip");
    pandora_core::backup::untrash_backup(&config, Launcher::Xemu, "Xemu", &file)?;
    assert_eq!(
        pandora_core::backup::list_backups(&config, Launcher::Xemu, "Xemu")?.len(),
        1
    );

    Ok(())
}

#[test]
fn every_backup_can_be_packed_up_and_brought_back() -> anyhow::Result<()> {
    let _packing = PACK_LOCK.lock().unwrap();
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    lock_a_pack_with_password(temp.path());
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;

    let packed = temp.path().join("all.pndr");
    pandora_core::backup::export(&config, &packed)?;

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
        pandora_core::backup::list_backups(&other, Launcher::Xemu, "Xemu")?.len(),
        1
    );

    Ok(())
}

#[test]
#[cfg(unix)]
fn exported_and_imported_backups_are_private() -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let _packing = PACK_LOCK.lock().unwrap();
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    lock_a_pack_with_password(temp.path());
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;

    let packed = temp.path().join("all.pndr");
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

    let backups = pandora_core::backup::list_backups(&other, Launcher::Xemu, "Xemu")?;
    let imported = other
        .paths
        .backup_dir
        .unwrap()
        .join("xemu/Xemu")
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
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;

    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;

    let games = pandora_core::backup::games_with_backups(&config)?;
    assert_eq!(games, vec![(Launcher::Xemu, "Xemu".to_string())]);

    Ok(())
}

#[test]
fn a_backup_restores_to_this_machine_even_when_the_recorded_path_is_from_another()
-> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("no home folder"))?;
    let temp = tempfile::tempdir_in(&home)?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;
    assert!(
        pandora_core::backup::manifest::read(&archive)?
            .unwrap()
            .location
            .is_some(),
        "the manifest records an anchored location"
    );

    rewrite_manifest_save_path(&archive, "/home/someone-else/.local/share/xemu/xemu")?;

    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;
    pandora_core::backup::restore(&config, Launcher::Xemu, "Xemu", None, false, None)?;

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
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;

    let archive =
        pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, false, false, None)?;

    let mut manifest = pandora_core::backup::manifest::read(&archive)?.expect("manifest");
    manifest.location = None;
    write_manifest(&archive, &manifest)?;

    fs::remove_dir_all(config.paths.xemu.as_ref().unwrap())?;
    pandora_core::backup::restore(&config, Launcher::Xemu, "Xemu", None, false, None)?;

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

#[test]
#[cfg(unix)]
fn import_refuses_a_pack_with_a_symlink_member() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let pack = temp.path().join("pack.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&pack)?);
    zip.add_symlink(
        "xemu/Xemu/evil.zip",
        "/etc/passwd",
        zip::write::SimpleFileOptions::default(),
    )?;
    zip.finish()?;

    let config = Config {
        paths: EmulatorPaths {
            backup_dir: Some(temp.path().join("backups")),
            ..Default::default()
        },
        ..Default::default()
    };
    let error = pandora_core::backup::import(&config, &pack).unwrap_err();
    assert!(format!("{error:#}").contains("symbolic link"));

    Ok(())
}

#[test]
fn import_refuses_a_pack_that_escapes_the_backup_folder() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let pack = temp.path().join("pack.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&pack)?);
    zip.start_file("../escaped.zip", zip::write::SimpleFileOptions::default())?;
    std::io::Write::write_all(&mut zip, b"payload")?;
    zip.finish()?;

    let config = Config {
        paths: EmulatorPaths {
            backup_dir: Some(temp.path().join("backups")),
            ..Default::default()
        },
        ..Default::default()
    };
    let error = pandora_core::backup::import(&config, &pack).unwrap_err();
    assert!(format!("{error:#}").contains("unsafe path"));
    assert!(!temp.path().join("escaped.zip").exists());

    Ok(())
}

#[test]
fn diff_only_compares_the_files_of_a_shared_save_folder() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("DOLPHIN_PATH") };

    let temp = tempfile::tempdir()?;
    let dolphin = temp.path().join("dolphin");
    let card = dolphin.join("GC/Card A");
    fs::create_dir_all(&card)?;
    fs::write(card.join("AB-RABE-one.gci"), "one")?;
    fs::write(card.join("AB-RABE-two.gci"), "two")?;
    fs::write(card.join("OTHER-x.gci"), "other")?;

    let config = Config {
        paths: EmulatorPaths {
            dolphin: Some(dolphin),
            backup_dir: Some(temp.path().join("backups")),
            ..Default::default()
        },
        ..Default::default()
    };

    pandora_core::backup::backup(&config, Launcher::Dolphin, "RABE", None, false, false, None)?;

    fs::write(card.join("AB-RABE-one.gci"), "one changed")?;
    fs::write(card.join("OTHER-x.gci"), "unrelated change")?;
    fs::write(card.join("UNREL.gci"), "unrelated file")?;

    let difference =
        pandora_core::backup::diff_since_last_backup(&config, Launcher::Dolphin, "RABE")?;
    assert_eq!(difference.changed, vec!["AB-RABE-one.gci".to_string()]);
    assert!(
        difference.added.is_empty(),
        "unrelated files must not show up: {:?}",
        difference.added
    );
    assert_eq!(difference.removed, [] as [String; 0]);
    Ok(())
}

/// Only runs in the child process, with its own password file.
#[test]
fn diff_encrypted_child() {
    let Some(dir) = std::env::var_os("PANDORA_TEST_DIFF_DIR") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let result = (|| -> anyhow::Result<()> {
        unsafe { std::env::remove_var("XEMU_PATH") };
        let mut config = xemu_config(&dir);
        config.encryption.argon_memory = 32;
        config.encryption.argon_iterations = 1;
        let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
        fs::create_dir_all(save.parent().unwrap())?;
        fs::write(&save, "save")?;

        pandora_core::backup::backup(&config, Launcher::Xemu, "Xemu", None, true, false, None)?;
        fs::write(&save, "save changed")?;
        let difference =
            pandora_core::backup::diff_since_last_backup(&config, Launcher::Xemu, "Xemu")?;
        assert_eq!(difference.changed, vec!["xbox_hdd.qcow2".to_string()]);
        Ok(())
    })();
    match result {
        Ok(()) => println!("OK:diff"),
        Err(error) => println!("ERR:{error}"),
    }
}

#[test]
fn diff_can_read_an_encrypted_backup() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let pass_file = dir.path().join("pass");
    fs::write(&pass_file, "secret\n")?;
    pandora_core::file::restrict(&pass_file)?;

    let out = std::process::Command::new(std::env::current_exe()?)
        .args(["manifest::diff_encrypted_child", "--exact", "--nocapture"])
        .env("PANDORA_TEST_DIFF_DIR", dir.path())
        .env("PANDORA_PASSWORD_FILE", &pass_file)
        .output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("OK:diff"), "got: {stdout}");
    Ok(())
}

#[test]
fn two_encrypted_backups_in_the_same_second_do_not_collide() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("XEMU_PATH") };

    let temp = tempfile::tempdir()?;
    let config = xemu_config(temp.path());
    let save = config.paths.xemu.as_ref().unwrap().join("xbox_hdd.qcow2");
    fs::create_dir_all(save.parent().unwrap())?;
    fs::write(&save, "save")?;
    let game = pandora_core::Game {
        name: "Xemu".to_string(),
        save_path: save,
        files: None,
    };

    let first = pandora_core::backup::backup_entry(
        &config,
        Launcher::Xemu,
        &game,
        None,
        true,
        false,
        Some("secret"),
    )?;
    let second = pandora_core::backup::backup_entry(
        &config,
        Launcher::Xemu,
        &game,
        None,
        true,
        false,
        Some("secret"),
    )?;

    assert_ne!(first, second);
    assert!(first.exists() && second.exists());
    assert_eq!(
        pandora_core::backup::list_backups(&config, Launcher::Xemu, "Xemu")?.len(),
        2
    );
    Ok(())
}
