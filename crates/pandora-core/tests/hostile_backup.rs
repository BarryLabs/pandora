//! A backup made by another program is read without trusting it.
//!
//! The files here are written by hand rather than by Pandora, the way a
//! backup from another machine, an older build or an attacker would be. They
//! follow `docs/format.md`.

use pandora_core::Game;
use pandora_core::backup::archive::{self, backup_encrypted};
use pandora_core::backup::crypto::encrypt_file;
use pandora_core::backup::manifest::Manifest;
use pandora_core::cli::Launcher;
use pandora_core::config::{BackupSettings, EncryptionSettings};
use std::fs;
use std::io::{Read, Write};
use tempfile::tempdir;

const fn cheap() -> EncryptionSettings {
    EncryptionSettings {
        argon_memory: 8 * 1024,
        argon_iterations: 1,
    }
}

/// The bytes of every file in a ZIP, by name.
fn read_zip(path: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    let mut zip = zip::ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
    let mut out = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).unwrap();
        let name = entry.name().unwrap().to_string();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        out.push((name, bytes));
    }
    out
}

/// A plaintext backup written exactly as `docs/format.md` describes it.
fn write_documented_backup(
    dir: &std::path::Path,
    save_name: &str,
    contents: &[u8],
) -> std::path::PathBuf {
    let dir = dir.to_path_buf();
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("documented.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    zip.start_file(save_name, zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(contents).unwrap();
    zip.start_file(
        pandora_core::backup::manifest::MANIFEST_NAME,
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    let manifest = r#"{
        "version": 1,
        "launcher": "xemu",
        "game": "Xemu",
        "game_id": null,
        "save_path": "/nowhere/xbox_hdd.qcow2",
        "location": { "anchor": "home", "relative": "Games/documented/xbox_hdd.qcow2" },
        "created": "2026-12-01T12:00:00+00:00",
        "game_files": null,
        "pandora_version": "0.8.1"
    }"#;
    zip.write_all(manifest.as_bytes()).unwrap();
    zip.finish().unwrap();
    path
}

#[test]
fn a_backup_written_from_the_documented_format_is_read() {
    let temp = tempdir().unwrap();
    let path = write_documented_backup(temp.path(), "xbox_hdd.qcow2", b"documented save");

    let entries = archive::list_entries(&path).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "xbox_hdd.qcow2");

    let manifest = pandora_core::backup::manifest::read(&path)
        .unwrap()
        .expect("the manifest the documentation describes");
    assert_eq!(manifest.launcher, "xemu");
    assert_eq!(manifest.game, "Xemu");
    let location = manifest.location.expect("an anchored location");
    assert_eq!(
        location.resolve().unwrap(),
        dirs::home_dir()
            .unwrap()
            .join("Games/documented/xbox_hdd.qcow2")
    );

    let out = temp.path().join("out");
    archive::unzip_file(&path, &out).unwrap();
    assert_eq!(
        fs::read(out.join("xbox_hdd.qcow2")).unwrap(),
        b"documented save"
    );
    assert!(
        !out.join(pandora_core::backup::manifest::MANIFEST_NAME)
            .exists(),
        "the manifest does not belong in the save folder"
    );
}

#[test]
fn a_backup_made_and_locked_by_pandora_round_trips() {
    let home = dirs::home_dir().unwrap();
    let temp = tempfile::Builder::new()
        .prefix("pandora-format-")
        .tempdir_in(home)
        .unwrap();
    let saves = temp.path().join("saves");
    fs::create_dir_all(saves.join("slot2")).unwrap();
    fs::write(saves.join("slot1.sav"), b"one").unwrap();
    fs::write(saves.join("slot2/slot2.sav"), b"two").unwrap();

    let enc = temp.path().join("backup.zip.enc");
    let manifest = Manifest::new(Launcher::Xemu, &Game::new("Xemu", saves.clone()));
    backup_encrypted(
        &saves,
        &enc,
        "pw",
        &cheap(),
        &BackupSettings::default(),
        &manifest,
    )
    .unwrap();

    let plain = temp.path().join("backup.zip");
    pandora_core::backup::crypto::decrypt_file(&enc, &plain, "pw", &cheap()).unwrap();

    let entries = read_zip(&plain);
    assert!(entries.iter().any(|(n, b)| n == "slot1.sav" && b == b"one"));
    assert!(
        entries
            .iter()
            .any(|(n, b)| n == "slot2/slot2.sav" && b == b"two")
    );
    let read_back = pandora_core::backup::manifest::read(&plain)
        .unwrap()
        .unwrap();
    assert_eq!(read_back.game, "Xemu");
    assert!(read_back.location.is_some());

    let out = temp.path().join("out");
    archive::unzip_file(&plain, &out).unwrap();
    assert_eq!(fs::read(out.join("slot1.sav")).unwrap(), b"one");
    assert_eq!(fs::read(out.join("slot2/slot2.sav")).unwrap(), b"two");
}

#[test]
fn a_locked_backup_of_the_documented_format_opens() {
    let temp = tempdir().unwrap();
    let plain = write_documented_backup(temp.path(), "xbox_hdd.qcow2", b"locked documented");
    let enc = temp.path().join("documented.zip.enc");
    encrypt_file(&plain, &enc, "pw", &cheap()).unwrap();

    let out = temp.path().join("documented.zip");
    pandora_core::backup::crypto::decrypt_file(&enc, &out, "pw", &cheap()).unwrap();
    assert_eq!(fs::read(&out).unwrap(), fs::read(&plain).unwrap());
}

#[test]
fn an_extra_leading_manifest_is_still_read() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("early-manifest.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    zip.start_file(
        pandora_core::backup::manifest::MANIFEST_NAME,
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(br#"{"version":1,"launcher":"xemu","game":"Xemu","game_id":null,"save_path":"/tmp/x","created":"2026-01-01T00:00:00Z","game_files":null,"pandora_version":"0.8.1"}"#)
        .unwrap();
    zip.start_file("xbox_hdd.qcow2", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"save").unwrap();
    zip.finish().unwrap();

    assert!(
        pandora_core::backup::manifest::read(&path)
            .unwrap()
            .is_some()
    );
    let out = temp.path().join("out");
    archive::unzip_file(&path, &out).unwrap();
    assert_eq!(fs::read(out.join("xbox_hdd.qcow2")).unwrap(), b"save");
}
