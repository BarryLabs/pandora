use pandora_core::backup::integrity::{
    ChecksumStatus, checksum_status, verify_checksum, write_checksum,
};
use std::fs;

#[test]
fn a_checksum_is_written_next_to_the_archive_and_notices_changes() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("a.zip");
    fs::write(&file, b"contents")?;

    assert_eq!(checksum_status(&file)?, ChecksumStatus::Missing);

    let sidecar = write_checksum(&file)?;
    assert!(sidecar.exists());
    assert_eq!(checksum_status(&file)?, ChecksumStatus::Valid);
    assert!(verify_checksum(&file)?);

    fs::write(&file, b"changed")?;
    assert_eq!(checksum_status(&file)?, ChecksumStatus::Mismatch);
    assert!(!verify_checksum(&file)?);

    Ok(())
}
