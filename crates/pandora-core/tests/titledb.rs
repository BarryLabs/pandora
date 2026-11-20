use std::fs;

use pandora_core::cli::Launcher;
use pandora_core::titledb::{TitleDb, load, resolve_name};

#[test]
fn a_name_is_used_when_there_is_one_and_the_id_otherwise() {
    let mut titles = std::collections::HashMap::new();
    titles.insert("yuzu:0100".to_string(), "Mapped".to_string());
    let db = TitleDb { titles };

    assert_eq!(resolve_name(Some(&db), Launcher::Yuzu, "0100"), "Mapped");
    assert_eq!(resolve_name(Some(&db), Launcher::Yuzu, "0200"), "0200");
    assert_eq!(
        resolve_name(None, Launcher::Yuzu, "0200"),
        "0200",
        "with no database, the id is used..."
    );
}

#[test]
fn a_toml_database_is_read() -> anyhow::Result<()> {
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
fn a_json_database_is_read() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("titles.json");
    fs::write(&path, r#"{"titles":{"yuzu:0100":"Game"}}"#)?;

    let db = load(&path)?;
    assert_eq!(db.titles["yuzu:0100"], "Game");

    Ok(())
}

#[test]
fn a_missing_database_is_not_an_error() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let db = load(&temp.path().join("titles.toml"))?;
    assert!(db.titles.is_empty());

    Ok(())
}
