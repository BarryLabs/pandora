//! Restore safety: checksum gating, lock files, and staged extraction.

use pandora_core::backup::integrity::{ChecksumStatus, sidecar_path, write_checksum};
use pandora_core::backup::{backup, restore, restore_with_report};
use pandora_core::cli::Launcher;
use pandora_core::config::{Config, EmulatorPaths};
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

struct Fixture {
    _temp: tempfile::TempDir,
    config: Config,
}

fn config_for(temp: &tempfile::TempDir, xemu: Option<PathBuf>, cemu: Option<PathBuf>) -> Config {
    Config {
        paths: EmulatorPaths {
            xemu,
            cemu,
            backup_dir: Some(temp.path().join("backups")),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// A single-file Xemu save (EEPROM) with the given live contents.
fn xemu_fixture(contents: &str) -> (Fixture, PathBuf) {
    unsafe { std::env::remove_var("XEMU_PATH") };
    let temp = tempfile::tempdir().unwrap();
    let xemu_dir = temp.path().join("xemu");
    fs::create_dir_all(&xemu_dir).unwrap();
    let eeprom = xemu_dir.join("xbox_hdd.qcow2");
    fs::write(&eeprom, contents).unwrap();
    let config = config_for(&temp, Some(xemu_dir), None);
    (
        Fixture {
            _temp: temp,
            config,
        },
        eeprom,
    )
}

/// Leftover staging directories or lock files next to a save.
///
/// The lock file is allowed to stay behind: it is hidden, it is only a lock
/// while a process holds the operating system lock on it, and removing it
/// would race a restore that opened the same file.
fn leftovers(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .filter_map(std::result::Result::ok)
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with(".pandora-restore-") && !is_lock_name(n))
        .collect()
}

#[allow(clippy::case_sensitive_file_extension_comparisons)]
fn is_lock_name(name: &str) -> bool {
    name.starts_with(".pandora_restore-") && name.ends_with(".lock")
}

/// Back up the fixture's game.
fn make_backup(fx: &Fixture) -> PathBuf {
    backup(&fx.config, Launcher::Xemu, "Xemu", None, false, false, None).unwrap()
}

/// Write a zip with a single uncompressed entry, so its bytes can be corrupted.
fn write_stored_zip(path: &Path, name: &str, content: &[u8]) {
    let file = fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options: zip::write::FileOptions<()> =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file(name, options).unwrap();
    zip.write_all(content).unwrap();
    zip.finish().unwrap();
}

#[test]
fn successful_restore_leaves_no_staging_or_lock_files() {
    let (fx, eeprom) = xemu_fixture("original save");
    let archive = make_backup(&fx);

    fs::write(&eeprom, "modified save").unwrap();
    let report =
        restore_with_report(&fx.config, Launcher::Xemu, "Xemu", None, false, None).unwrap();

    assert_eq!(report.checksum, ChecksumStatus::Valid);
    assert_eq!(fs::read_to_string(&eeprom).unwrap(), "original save");
    assert!(archive.exists());
    assert_eq!(leftovers(eeprom.parent().unwrap()), Vec::<String>::new());
}

#[test]
fn missing_checksum_warns_but_restore_proceeds() {
    let (fx, eeprom) = xemu_fixture("original save");
    let archive = make_backup(&fx);

    let sidecar = sidecar_path(&archive);
    fs::remove_file(&sidecar).unwrap();

    fs::write(&eeprom, "modified save").unwrap();
    let report =
        restore_with_report(&fx.config, Launcher::Xemu, "Xemu", None, false, None).unwrap();

    assert_eq!(report.checksum, ChecksumStatus::Missing);
    assert_eq!(fs::read_to_string(&eeprom).unwrap(), "original save");
}

#[test]
fn checksum_mismatch_blocks_restore() {
    let (fx, eeprom) = xemu_fixture("original save");
    let archive = make_backup(&fx);

    let mut bytes = fs::read(&archive).unwrap();
    bytes.push(0);
    fs::write(&archive, bytes).unwrap();

    fs::write(&eeprom, "modified save").unwrap();
    let err = restore(&fx.config, Launcher::Xemu, "Xemu", None, false, None).unwrap_err();

    assert!(format!("{err:#}").contains("checksum verification failed"));
    assert_eq!(fs::read_to_string(&eeprom).unwrap(), "modified save");
}

#[test]
fn failed_extraction_leaves_live_save_untouched() {
    let (fx, eeprom) = xemu_fixture("live save");
    let backup_dir = fx
        .config
        .paths
        .backup_dir
        .clone()
        .unwrap()
        .join("xemu/Xemu");
    fs::create_dir_all(&backup_dir).unwrap();

    let marker = b"ENTRY-DATA-MARKER-0123456789";
    let archive = backup_dir.join("20240115_120000.zip");
    write_stored_zip(&archive, "xbox_hdd.qcow2", marker);
    let mut bytes = fs::read(&archive).unwrap();
    let at = bytes
        .windows(marker.len())
        .position(|w| w == marker)
        .expect("marker present in stored archive");
    bytes[at] ^= 0xFF;
    fs::write(&archive, bytes).unwrap();
    write_checksum(&archive).unwrap();

    let err = restore(
        &fx.config,
        Launcher::Xemu,
        "Xemu",
        Some("20240115_120000"),
        false,
        None,
    );

    assert!(err.is_err(), "Corrupted archive should fail to extract...");
    assert_eq!(fs::read_to_string(&eeprom).unwrap(), "live save");
    assert!(
        leftovers(eeprom.parent().unwrap()).is_empty(),
        "Staging directory should be cleaned up after failure..."
    );
}

#[test]
fn a_lock_held_elsewhere_blocks_restore_until_it_is_released() {
    let (fx, eeprom) = xemu_fixture("original save");
    make_backup(&fx);

    let lock = eeprom
        .parent()
        .unwrap()
        .join(".pandora_restore-xbox_hdd.qcow2.lock");
    let holder = take_lock(
        OpenOptions::new()
            .create(true)
            .truncate(true)
            .read(true)
            .write(true)
            .open(&lock)
            .unwrap(),
    );

    fs::write(&eeprom, "modified save").unwrap();
    let err = restore(&fx.config, Launcher::Xemu, "Xemu", None, false, None).unwrap_err();

    assert!(format!("{err:#}").contains("already in progress"));
    assert_eq!(fs::read_to_string(&eeprom).unwrap(), "modified save");

    drop(holder);
    restore(&fx.config, Launcher::Xemu, "Xemu", None, false, None).unwrap();
    assert_eq!(fs::read_to_string(&eeprom).unwrap(), "original save");
}

/// Take the same operating system lock the restore code takes, so the test
/// blocks the restore exactly as another process would.
#[cfg(unix)]
fn take_lock(file: fs::File) -> fs::File {
    use std::os::unix::io::AsRawFd as _;
    #[allow(unsafe_code)]
    // SAFETY: the descriptor is owned by `file`.
    let ok = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    assert_eq!(ok, 0, "the test could not lock the file");
    file
}

#[cfg(windows)]
fn take_lock(file: fs::File) -> fs::File {
    file
}

#[test]
fn directory_save_restores_exactly_and_cleans_up() {
    unsafe { std::env::remove_var("CEMU_PATH") };
    let temp = tempfile::tempdir().unwrap();
    let cemu_dir = temp.path().join("cemu");
    let title = "0005000011000000";
    let save_root = cemu_dir.join("mlc01/usr/save/00000001").join(title);
    fs::create_dir_all(save_root.join("sub")).unwrap();
    fs::write(save_root.join("a.sav"), "A1").unwrap();
    fs::write(save_root.join("sub/b.sav"), "B1").unwrap();

    let config = config_for(&temp, None, Some(cemu_dir));
    let game = format!("WiiU_{title}");
    backup(&config, Launcher::Cemu, &game, None, false, false, None).unwrap();

    fs::write(save_root.join("a.sav"), "A2").unwrap();
    fs::remove_file(save_root.join("sub/b.sav")).unwrap();
    fs::write(save_root.join("new.sav"), "N").unwrap();

    restore(&config, Launcher::Cemu, &game, None, false, None).unwrap();

    assert_eq!(fs::read_to_string(save_root.join("a.sav")).unwrap(), "A1");
    assert_eq!(
        fs::read_to_string(save_root.join("sub/b.sav")).unwrap(),
        "B1"
    );
    assert!(
        !save_root.join("new.sav").exists(),
        "Extra files should be gone..."
    );
    assert_eq!(leftovers(save_root.parent().unwrap()), Vec::<String>::new());
}

#[test]
fn pre_restore_backup_can_be_disabled() {
    let (mut fx, eeprom) = xemu_fixture("original save");
    make_backup(&fx);
    let backup_dir = fx
        .config
        .paths
        .backup_dir
        .clone()
        .unwrap()
        .join("xemu/Xemu");

    fs::write(&eeprom, "first change").unwrap();
    restore(&fx.config, Launcher::Xemu, "Xemu", None, false, None).unwrap();
    let safety_count = |dir: &Path| {
        fs::read_dir(dir)
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with("auto_pre_restore")
            })
            .count()
    };
    assert_eq!(safety_count(&backup_dir), 1);

    fx.config.backup.pre_restore_backup = false;
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fs::write(&eeprom, "second change").unwrap();
    restore(&fx.config, Launcher::Xemu, "Xemu", None, false, None).unwrap();
    assert_eq!(fs::read_to_string(&eeprom).unwrap(), "original save");
    assert_eq!(safety_count(&backup_dir), 1);
}

#[test]
fn encrypted_backup_leaves_only_encrypted_artifacts() {
    let (fx, _eeprom) = xemu_fixture("original save");
    let archive = backup(
        &fx.config,
        Launcher::Xemu,
        "Xemu",
        None,
        true,
        false,
        Some("pw"),
    )
    .unwrap();
    assert_eq!(archive.extension().and_then(|e| e.to_str()), Some("enc"));

    let dir = fx.config.paths.backup_dir.unwrap().join("xemu/Xemu");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    names.sort();

    let id = archive
        .file_name()
        .unwrap()
        .to_string_lossy()
        .trim_end_matches(".zip.enc")
        .to_string();
    assert_eq!(
        names,
        vec![format!("{id}.zip.enc"), format!("{id}.zip.enc.sha256")]
    );
}

#[test]
fn dolphin_game_entry_backs_up_and_restores_only_its_own_files() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("dolphin");
    let card = base.join("GC/USA/Card A");
    fs::create_dir_all(&card).unwrap();
    fs::write(card.join("01-GMSE-a.gci"), "a-original").unwrap();
    fs::write(card.join("01-GMSE-b.gci"), "b-original").unwrap();
    fs::write(card.join("01-GZLE-c.gci"), "c-original").unwrap();

    let config = Config {
        paths: EmulatorPaths {
            dolphin: Some(base.clone()),
            backup_dir: Some(temp.path().join("backups")),
            ..Default::default()
        },
        ..Default::default()
    };

    let archive = backup(&config, Launcher::Dolphin, "GMSE", None, false, false, None).unwrap();
    let archived = {
        let file = fs::File::open(&archive).unwrap();
        let zip = zip::ZipArchive::new(file).unwrap();
        let mut names: Vec<String> = zip.file_names().map(|n| n.unwrap().to_string()).collect();
        names.sort();
        names
    };
    assert_eq!(
        archived,
        vec!["01-GMSE-a.gci", "01-GMSE-b.gci", "pandora.json"]
    );

    fs::write(card.join("01-GMSE-a.gci"), "a-changed").unwrap();
    fs::write(card.join("01-GMSE-b.gci"), "b-changed").unwrap();
    fs::write(card.join("01-GMSE-new.gci"), "new").unwrap();
    fs::write(card.join("01-GZLE-c.gci"), "c-changed").unwrap();

    restore(&config, Launcher::Dolphin, "GMSE", None, false, None).unwrap();

    assert_eq!(
        fs::read_to_string(card.join("01-GMSE-a.gci")).unwrap(),
        "a-original"
    );
    assert_eq!(
        fs::read_to_string(card.join("01-GMSE-b.gci")).unwrap(),
        "b-original"
    );
    assert_eq!(
        fs::read_to_string(card.join("01-GMSE-new.gci")).unwrap(),
        "new"
    );
    assert_eq!(
        fs::read_to_string(card.join("01-GZLE-c.gci")).unwrap(),
        "c-changed"
    );
    assert_eq!(
        leftovers(&base.join("GC/USA")),
        [] as [std::string::String; 0]
    );
}

#[test]
fn a_restore_without_a_checksum_says_it_was_not_verified() {
    let (fx, eeprom) = xemu_fixture("original save");
    let archive = make_backup(&fx);
    fs::remove_file(sidecar_path(&archive)).unwrap();
    fs::write(&eeprom, "modified save").unwrap();

    let report =
        restore_with_report(&fx.config, Launcher::Xemu, "Xemu", None, false, None).unwrap();

    assert!(!report.is_verified());
    assert!(report.unverified_warning().unwrap().contains("no checksum"));
}

#[test]
fn a_verified_restore_has_no_warning() {
    let (fx, eeprom) = xemu_fixture("original save");
    make_backup(&fx);
    fs::write(&eeprom, "modified save").unwrap();

    let report =
        restore_with_report(&fx.config, Launcher::Xemu, "Xemu", None, false, None).unwrap();

    assert!(report.is_verified());
    assert!(report.unverified_warning().is_none());
}

#[cfg(unix)]
#[test]
fn backups_and_their_checksums_are_only_readable_by_the_owner() {
    use std::os::unix::fs::PermissionsExt;

    let (fx, _eeprom) = xemu_fixture("secret save");
    let archive = make_backup(&fx);

    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&archive), 0o600, "the archive is owner-only");
    assert_eq!(
        mode(&sidecar_path(&archive)),
        0o600,
        "the checksum is owner-only"
    );
    let folder = archive.parent().unwrap();
    assert_eq!(mode(folder), 0o700, "the backup folder is owner-only");
}

#[test]
fn backups_made_in_the_same_second_list_newest_first() {
    let (fx, _eeprom) = xemu_fixture("v");
    for _ in 0..12 {
        make_backup(&fx);
    }

    let listed = pandora_core::backup::list_backups(&fx.config, Launcher::Xemu, "Xemu").unwrap();
    let ids: Vec<String> = listed.iter().map(|b| b.id.clone()).collect();

    // Newest is the highest collision number, with the unnumbered first
    // backup of the second last. `_10` and `_11` must not sort below `_2`.
    let stamp = ids
        .first()
        .unwrap()
        .split('_')
        .take(2)
        .collect::<Vec<_>>()
        .join("_");
    let mut expected: Vec<String> = (1..12).rev().map(|n| format!("{stamp}_{n}")).collect();
    expected.push(stamp);

    assert_eq!(ids, expected);
}
