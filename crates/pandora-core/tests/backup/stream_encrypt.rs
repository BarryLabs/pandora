//! The streaming encryptor must produce the same format that `decrypt_file`
//! reads, across chunk boundaries, and must refuse to decrypt a truncated file.

use pandora_core::backup::crypto::{StreamEncryptor, decrypt_file, encrypt_file};
use pandora_core::config::EncryptionSettings;
use std::fs;
use std::io::Write;
use tempfile::tempdir;

const CHUNK: usize = 1024 * 1024;

/// Bytes that vary, so a chunk shuffled out of place would be noticed.
fn pattern(len: usize) -> Vec<u8> {
    (0..len).map(|i| u8::try_from(i % 251).unwrap()).collect()
}

const fn cheap() -> EncryptionSettings {
    EncryptionSettings {
        argon_memory: 8 * 1024,
        argon_iterations: 1,
    }
}

fn stream_to_file(path: &std::path::Path, data: &[u8], pass: &str, writes: usize) {
    let file = fs::File::create(path).unwrap();
    let mut enc = StreamEncryptor::new(file, pass, &cheap()).unwrap();
    // Write in uneven pieces, so chunk boundaries fall inside writes.
    let step = (data.len() / writes).max(1);
    for piece in data.chunks(step) {
        enc.write_all(piece).unwrap();
    }
    enc.finish().unwrap();
}

#[test]
fn streamed_output_decrypts_with_the_existing_reader() {
    let dir = tempdir().unwrap();
    // Three full chunks plus a partial one.
    let data: Vec<u8> = pattern(3 * CHUNK + 777);

    let enc = dir.path().join("stream.enc");
    stream_to_file(&enc, &data, "hunter2", 13);

    let out = dir.path().join("out.bin");
    decrypt_file(&enc, &out, "hunter2", &cheap()).unwrap();
    assert_eq!(fs::read(&out).unwrap(), data);
}

#[test]
fn streamed_and_whole_file_encryption_agree_in_format() {
    let dir = tempdir().unwrap();
    let data: Vec<u8> = pattern(CHUNK + 5);

    let plain = dir.path().join("plain.bin");
    fs::write(&plain, &data).unwrap();
    let whole = dir.path().join("whole.enc");
    encrypt_file(&plain, &whole, "pw", &cheap()).unwrap();

    // Each file read by the other side's reader.
    let streamed = dir.path().join("streamed.enc");
    stream_to_file(&streamed, &data, "pw", 1);

    let a = dir.path().join("a.bin");
    let b = dir.path().join("b.bin");
    decrypt_file(&whole, &a, "pw", &cheap()).unwrap();
    decrypt_file(&streamed, &b, "pw", &cheap()).unwrap();
    assert_eq!(fs::read(&a).unwrap(), data);
    assert_eq!(fs::read(&b).unwrap(), data);
}

#[test]
fn empty_input_round_trips() {
    let dir = tempdir().unwrap();
    let enc = dir.path().join("empty.enc");
    stream_to_file(&enc, &[], "pw", 1);
    let out = dir.path().join("out.bin");
    decrypt_file(&enc, &out, "pw", &cheap()).unwrap();
    assert_eq!(fs::read(&out).unwrap().len(), 0);
}

#[test]
fn wrong_password_is_refused() {
    let dir = tempdir().unwrap();
    let enc = dir.path().join("s.enc");
    stream_to_file(&enc, b"secret saves", "right", 1);
    let out = dir.path().join("out.bin");
    assert!(decrypt_file(&enc, &out, "wrong", &cheap()).is_err());
    assert!(
        !out.exists(),
        "nothing is written when the password is wrong"
    );
}

#[test]
fn a_truncated_stream_is_refused() {
    let dir = tempdir().unwrap();
    let data: Vec<u8> = pattern(2 * CHUNK);
    let enc = dir.path().join("s.enc");
    stream_to_file(&enc, &data, "pw", 4);

    // Chop the end marker and part of the last chunk off.
    let bytes = fs::read(&enc).unwrap();
    fs::write(&enc, &bytes[..bytes.len() - 100]).unwrap();

    let out = dir.path().join("out.bin");
    assert!(decrypt_file(&enc, &out, "pw", &cheap()).is_err());
    assert!(!out.exists());
}

/// The security property the streaming change exists for: an encrypted backup
/// of a save folder must never leave the plaintext zip on disk, and the file
/// that is left must restore to the original saves.
#[test]
fn an_encrypted_backup_never_writes_a_plaintext_zip() {
    use pandora_core::backup::archive::backup_encrypted;
    use pandora_core::backup::crypto::decrypt_file;
    use pandora_core::backup::manifest::Manifest;
    use pandora_core::config::BackupSettings;

    let dir = tempdir().unwrap();
    let saves = dir.path().join("saves");
    fs::create_dir_all(saves.join("sub")).unwrap();
    let secret = b"PLAINTEXT-SAVE-MARKER-0xDEADBEEF";
    fs::write(saves.join("slot1.sav"), secret).unwrap();
    fs::write(saves.join("sub/slot2.sav"), b"second slot").unwrap();

    let dst = dir.path().join("out").join("backup.zip.enc");
    fs::create_dir_all(dst.parent().unwrap()).unwrap();

    let manifest = Manifest::new(
        pandora_core::cli::Launcher::Steam,
        &pandora_core::Game::new("Test", saves.clone()),
    );

    backup_encrypted(
        &saves,
        &dst,
        "pw",
        &cheap(),
        &BackupSettings::default(),
        &manifest,
    )
    .unwrap();

    // The save folder itself is expected to hold plaintext; the property is
    // about what the backup wrote. Nothing in the output may contain it, and no
    // stray plaintext `.zip` may appear anywhere the backup could have put one.
    let mut leftovers = Vec::new();
    for entry in walk(&dir.path().join("out")).into_iter().chain(
        walk(&saves)
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "zip")),
    ) {
        let bytes = fs::read(&entry).unwrap();
        assert!(
            !bytes.windows(secret.len()).any(|w| w == secret),
            "plaintext save found in {}",
            entry.display()
        );
        if entry.extension().is_some_and(|e| e == "zip") {
            leftovers.push(entry);
        }
    }
    assert!(
        leftovers.is_empty(),
        "plaintext zip left on disk: {leftovers:?}"
    );

    // And it must decrypt back to a valid archive holding the save.
    let restored_zip = dir.path().join("restored.zip");
    decrypt_file(&dst, &restored_zip, "pw", &cheap()).unwrap();
    let mut zip = zip::ZipArchive::new(fs::File::open(&restored_zip).unwrap()).unwrap();
    let mut found = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut buf).unwrap();
        found.push((f.name().unwrap().to_string(), buf));
    }
    assert!(found.iter().any(|(n, b)| n == "slot1.sav" && b == secret));
    assert!(found.iter().any(|(n, _)| n == "sub/slot2.sav"));
}

fn walk(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out
}
