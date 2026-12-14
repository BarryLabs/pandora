//! The "new machine" acceptance test for the storage roadmap: an encrypted
//! backup stored as opaque objects on one machine is recovered on a second
//! machine that shares nothing but the password and the format contract.

use anyhow::Result;
use pandora_core::backup::integrity::{ChecksumStatus, checksum_status};
use pandora_core::cli::Launcher;
use pandora_core::config::{Config, EmulatorPaths};
use pandora_core::storage::{Backend, LocalBackend, ObjectId};
use std::fs;
use std::io::Write;
use std::path::Path;

fn config_for(root: &Path, saves: &Path) -> Config {
    Config {
        paths: EmulatorPaths {
            xemu: Some(saves.to_path_buf()),
            backup_dir: Some(root.join("backups")),
            ..Default::default()
        },
        encryption: pandora_core::config::EncryptionSettings {
            argon_memory: 32,
            argon_iterations: 1,
        },
        ..Default::default()
    }
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = pandora_core::file::create_private_file_new(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

/// An encrypted backup survives being stored as opaque objects and recovered
/// on a machine with a different config and no access to the first machine.
#[test]
fn a_new_machine_recovers_a_backup_from_opaque_objects() -> Result<()> {
    let machine_a = tempfile::tempdir()?;
    let machine_b = tempfile::tempdir()?;
    let store_dir = tempfile::tempdir()?;

    let a_saves = machine_a.path().join("saves");
    fs::create_dir_all(&a_saves)?;
    let save = a_saves.join("xbox_hdd.qcow2");
    fs::write(&save, b"the save file contents from machine A")?;

    let config_a = config_for(machine_a.path(), &a_saves);
    let game = pandora_core::Game {
        name: "Xemu".to_string(),
        save_path: save,
        files: None,
    };
    let password = "correct horse battery staple";
    let encrypted = pandora_core::backup::backup_entry(
        &config_a,
        Launcher::Xemu,
        &game,
        None,
        true,
        false,
        Some(password),
    )?;

    let id = encrypted
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap()
        .strip_suffix(".zip.enc")
        .expect("encrypted backup ends with .zip.enc")
        .to_owned();
    let archive_bytes = fs::read(&encrypted)?;
    let a_sidecar = encrypted.with_file_name(format!(
        "{}.sha256",
        encrypted.file_name().unwrap().to_string_lossy()
    ));
    let sidecar_bytes = fs::read(&a_sidecar)?;

    // The object store sees only ciphertext: neither the save content nor the
    // game name appears in the stored bytes.
    assert!(!archive_bytes.windows(10).any(|w| w == b"the save f"));
    assert!(!archive_bytes.windows(4).any(|w| w == b"Xemu"));

    let store = LocalBackend::open(store_dir.path().join("objects"))?;
    let archive_id = ObjectId::parse(&format!("xemu-Xemu-{id}.zip.enc"))?;
    let sidecar_id = ObjectId::parse(&format!("xemu-Xemu-{id}.zip.enc.sha256"))?;
    store.put(&archive_id, &archive_bytes)?;
    store.put(&sidecar_id, &sidecar_bytes)?;
    assert_eq!(store.list()?, vec![archive_id.clone(), sidecar_id.clone()]);
    assert_eq!(store.get(&archive_id)?, archive_bytes);

    // Machine B starts empty: no saves, no backups, no title database.
    let b_saves = machine_b.path().join("somewhere-else");
    fs::create_dir_all(&b_saves)?;
    let config_b = config_for(machine_b.path(), &b_saves);
    let b_archive = config_b
        .paths
        .backup_dir
        .as_ref()
        .unwrap()
        .join("xemu")
        .join("Xemu")
        .join(format!("{id}.zip.enc"));
    write_private(&b_archive, &store.get(&archive_id)?)?;
    let b_sidecar = b_archive.with_file_name(format!(
        "{}.sha256",
        b_archive.file_name().unwrap().to_string_lossy()
    ));
    write_private(&b_sidecar, &store.get(&sidecar_id)?)?;

    assert_eq!(checksum_status(&b_archive)?, ChecksumStatus::Valid);

    let target = b_saves.join("xbox_hdd.qcow2");
    let report = pandora_core::backup::restore_to(
        &config_b,
        Launcher::Xemu,
        "Xemu",
        Some(&id),
        false,
        Some(password),
        Some(&b_saves),
    )?;
    assert_eq!(report.checksum, ChecksumStatus::Valid);
    assert_eq!(fs::read(&target)?, b"the save file contents from machine A");

    let wrong = pandora_core::backup::restore_to(
        &config_b,
        Launcher::Xemu,
        "Xemu",
        Some(&id),
        false,
        Some("wrong password"),
        Some(&b_saves),
    );
    assert!(wrong.is_err(), "the wrong password must not restore");

    store.delete(&archive_id)?;
    store.delete(&sidecar_id)?;
    assert_eq!(store.list()?, Vec::<ObjectId>::new());
    Ok(())
}
