//! Compression format compatibility. Backups made before the switch to zstd
//! are deflate archives, and they must keep restoring.

use pandora_core::backup::archive::{unzip_file, zip_dir};
use std::fs;
use std::io::Write;
use tempfile::tempdir;

fn saves(root: &std::path::Path) {
    fs::create_dir_all(root.join("slots")).unwrap();
    let body: Vec<u8> = b"[stats] hp=99 gold=1234 zone=forest\n".repeat(4000);
    fs::write(root.join("slots/slot1.sav"), &body).unwrap();
    fs::write(root.join("config.ini"), b"volume=7\nfullscreen=1\n").unwrap();
}

/// Build a deflate archive exactly as the pre-zstd code did.
fn legacy_deflate_archive(dst: &std::path::Path, src: &std::path::Path) {
    let file = fs::File::create(dst).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));
    for name in ["slots/slot1.sav", "config.ini"] {
        zip.start_file(name, opts).unwrap();
        zip.write_all(&fs::read(src.join(name)).unwrap()).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn a_legacy_deflate_backup_still_restores() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("saves");
    saves(&src);

    let old = dir.path().join("old.zip");
    legacy_deflate_archive(&old, &src);

    let out = dir.path().join("out");
    unzip_file(&old, &out).unwrap();
    assert_eq!(
        fs::read(out.join("config.ini")).unwrap(),
        b"volume=7\nfullscreen=1\n"
    );
    assert_eq!(
        fs::read(out.join("slots/slot1.sav")).unwrap(),
        fs::read(src.join("slots/slot1.sav")).unwrap()
    );
}

#[test]
fn new_backups_round_trip_and_are_smaller_than_stored() {
    use pandora_core::config::BackupSettings;
    let dir = tempdir().unwrap();
    let src = dir.path().join("saves");
    saves(&src);

    let stored = dir.path().join("stored.zip");
    zip_dir(&src, &stored, 0, &[]).unwrap();
    let packed = dir.path().join("packed.zip");
    zip_dir(&src, &packed, 6, &[]).unwrap();

    assert!(fs::metadata(&packed).unwrap().len() < fs::metadata(&stored).unwrap().len());

    let out = dir.path().join("out");
    unzip_file(&packed, &out).unwrap();
    assert_eq!(
        fs::read(out.join("slots/slot1.sav")).unwrap(),
        fs::read(src.join("slots/slot1.sav")).unwrap()
    );
    let _ = BackupSettings::default();
}

#[test]
fn new_backups_are_written_with_zstd() {
    let dir = tempdir().unwrap();
    let src = dir.path().join("saves");
    saves(&src);
    let packed = dir.path().join("packed.zip");
    zip_dir(&src, &packed, 6, &[]).unwrap();

    let mut zip = zip::ZipArchive::new(fs::File::open(&packed).unwrap()).unwrap();
    for i in 0..zip.len() {
        let entry = zip.by_index(i).unwrap();
        if entry.is_dir() {
            continue;
        }
        assert_eq!(
            entry.compression(),
            zip::CompressionMethod::Zstd,
            "{}",
            entry.name().map(|n| n.to_string()).unwrap_or_default()
        );
    }
}
