use pandora::utils::{clear_dir, sanitize, unzip_file, zip_dir};
use std::fs;

#[test]
fn test_sanitize_replaces_invalid_chars() {
    assert_eq!(sanitize("Game/Game: Name"), "Game_Game_ Name");
    assert_eq!(sanitize("Game<>*|?\"\\Name"), "Game_______Name");
    assert_eq!(sanitize("Normal Name"), "Normal Name");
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

#[test]
fn test_clear_dir_removes_contents_but_keeps_dir() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path().join("clearme");

    fs::create_dir_all(&dir)?;
    fs::write(dir.join("file.txt"), "content")?;
    fs::create_dir(dir.join("subdir"))?;

    clear_dir(&dir)?;

    assert!(dir.exists());
    assert!(fs::read_dir(&dir)?.next().is_none());

    Ok(())
}
