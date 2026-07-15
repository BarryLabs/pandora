use std::collections::HashMap;
use std::fs;

use pandora::cli::Launcher;
use pandora::titledb::{TitleDb, key, load, resolve_name};

#[test]
fn key_uses_lowercase_launcher_and_id() {
    assert_eq!(key(Launcher::Yuzu, "ABCD"), "yuzu:abcd");
}

#[test]
fn resolve_name_falls_back_to_raw_id() {
    let db = TitleDb::default();
    assert_eq!(resolve_name(Some(&db), Launcher::Yuzu, "0100"), "0100");
}

#[test]
fn resolve_name_uses_mapping_when_present() {
    let mut titles = HashMap::new();
    titles.insert("yuzu:0100".to_string(), "Mapped".to_string());
    let db = TitleDb { titles };
    assert_eq!(resolve_name(Some(&db), Launcher::Yuzu, "0100"), "Mapped");
}

#[test]
fn load_missing_file_returns_empty_db() {
    let path = std::path::Path::new("/tmp/pandora_missing_titles_test.toml");
    assert!(load(path).is_ok());
    assert!(load(path).unwrap().titles.is_empty());
}

#[test]
fn load_toml_title_db() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("titles.toml");
    fs::write(
        &path,
        r#"[titles]
"yuzu:0100" = "Game"
"#,
    )?;

    let db = load(&path)?;
    assert_eq!(db.titles["yuzu:0100"], "Game");
    Ok(())
}

#[test]
fn load_json_title_db() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("titles.json");
    fs::write(&path, r#"{"titles":{"yuzu:0100":"Game"}}"#)?;

    let db = load(&path)?;
    assert_eq!(db.titles["yuzu:0100"], "Game");
    Ok(())
}
