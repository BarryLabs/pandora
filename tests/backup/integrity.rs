use pandora::backup::integrity::{
    ChecksumStatus, checksum_status, sidecar_path, verify_checksum, write_checksum,
};
use std::fs;
use std::path::Path;

#[test]
fn test_sha256_and_checksum_roundtrip() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("data.bin");
    fs::write(&file, b"hello checksum")?;

    let sidecar = write_checksum(&file)?;
    assert!(sidecar.exists());
    assert!(verify_checksum(&file)?);

    Ok(())
}

#[test]
fn test_verify_checksum_detects_corruption() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("data.bin");
    fs::write(&file, b"original")?;
    let _sidecar = write_checksum(&file)?;

    fs::write(&file, b"tampered")?;
    assert!(!verify_checksum(&file)?);

    Ok(())
}

#[test]
fn checksum_status_reports_valid_mismatch_and_missing() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("a.zip");
    fs::write(&file, b"contents")?;

    assert_eq!(checksum_status(&file)?, ChecksumStatus::Missing);

    write_checksum(&file)?;
    assert_eq!(checksum_status(&file)?, ChecksumStatus::Valid);

    fs::write(&file, b"changed")?;
    assert_eq!(checksum_status(&file)?, ChecksumStatus::Mismatch);

    Ok(())
}

#[test]
fn sidecar_path_appends_sha256_to_file_name() {
    assert_eq!(
        sidecar_path(Path::new("/backups/xemu/EEPROM/20240115_120000.zip")),
        Path::new("/backups/xemu/EEPROM/20240115_120000.zip.sha256")
    );
}
