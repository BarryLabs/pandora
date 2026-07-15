use pandora::backup::archive::{should_exclude, unzip_file, zip_dir};
use std::fs;

#[test]
fn test_should_exclude_supports_prefix_and_suffix_globs() {
    assert!(should_exclude(
        std::path::Path::new("/tmp/cache.dat"),
        &["*.dat".to_string()]
    ));
    assert!(should_exclude(
        std::path::Path::new("/tmp/cache"),
        &["cache".to_string()]
    ));
    assert!(!should_exclude(
        std::path::Path::new("/tmp/save.sav"),
        &["*.dat".to_string()]
    ));
}

#[test]
fn test_zip_and_unzip_roundtrip() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let src = temp.path().join("source");
    let dst = temp.path().join("archive.zip");
    let extract = temp.path().join("extracted");

    fs::create_dir_all(&src)?;
    fs::write(src.join("save.dat"), "save data")?;
    fs::write(src.join("config.ini"), "settings")?;
    fs::create_dir(src.join("subdir"))?;
    fs::write(src.join("subdir/nested.txt"), "nested")?;

    zip_dir(&src, &dst, 6, &[])?;
    assert!(dst.exists());

    unzip_file(&dst, &extract)?;

    assert!(extract.join("save.dat").exists());
    assert_eq!(fs::read_to_string(extract.join("save.dat"))?, "save data");
    assert!(extract.join("subdir/nested.txt").exists());

    Ok(())
}
