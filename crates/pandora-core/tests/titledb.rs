use std::collections::HashMap;
use std::fs;

use pandora_core::cli::Launcher;
use pandora_core::titledb::{self, TitleDb, load, resolve_name};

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

#[test]
fn a_name_given_to_a_family_names_the_game_in_every_launcher_of_it() {
    let mut titles = HashMap::new();
    titles.insert(
        "switch:0400486024dec000".to_string(),
        "A Switch 2 Game".to_string(),
    );
    let db = TitleDb { titles };

    for launcher in [
        Launcher::Yuzu,
        Launcher::Citron,
        Launcher::Torzu,
        Launcher::Eden,
    ] {
        assert_eq!(
            resolve_name(Some(&db), launcher, "0400486024DEC000"),
            "A Switch 2 Game"
        );
    }

    let mut db = db;
    db.set("yuzu", "0400486024DEC000", "Yuzu's Name");
    assert_eq!(
        db.name(Launcher::Yuzu, "0400486024DEC000"),
        Some("Yuzu's Name")
    );
    assert_eq!(
        db.name(Launcher::Eden, "0400486024DEC000"),
        Some("A Switch 2 Game")
    );

    assert_eq!(
        resolve_name(Some(&db), Launcher::Dolphin, "0400486024DEC000"),
        "0400486024DEC000"
    );
}

#[test]
fn families_are_named() {
    assert_eq!(titledb::family(Launcher::Eden), Some("switch"));
    assert!(titledb::families().contains(&"switch"));
    assert_eq!(titledb::family(Launcher::Dolphin), None);
}

#[test]
fn a_name_is_set_and_removed_by_launcher_or_family() {
    let mut db = TitleDb::default();
    db.set("switch", "0400", "Game");
    assert_eq!(db.titles["switch:0400"], "Game");

    db.set("eden", "0400", "Game Again");
    assert_eq!(db.titles.len(), 2);

    assert!(db.remove("eden", "0400"));
    assert!(!db.remove("eden", "0400"));
    assert_eq!(db.titles.len(), 1);
}

#[test]
fn names_are_saved_and_read_back_in_their_own_format() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let mut db = TitleDb::default();
    db.set(
        "switch",
        "0400486024DEC000",
        "The Legend of Zelda: Ocarina of Time",
    );

    for name in ["titles.toml", "titles.json"] {
        let path = temp.path().join(name);
        db.save(&path)?;

        let read = load(&path)?;
        assert_eq!(read.titles, db.titles, "{name} round-trips");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path)?.permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "{name} is private");
        }

        db.save(&path)?;
        assert_eq!(load(&path)?.titles, db.titles);
    }

    Ok(())
}

#[test]
fn another_programs_title_database_is_imported_for_the_switch_family() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("titles.US.en.json");
    fs::write(
        &file,
        r#"{
            "70010000000023": {
                "id": "01007EF00011E000",
                "name": "The Legend of Zelda™: Breath of the Wild"
            },
            "70010000099999": {
                "id": "0400486024DEC000",
                "name": "The Legend of Zelda: Ocarina of Time"
            },
            "70010000000024": { "id": "0100000000010000", "name": "" },
            "70010000000025": { "id": null, "name": "No ID Here" }
        }"#,
    )?;

    let mut db = TitleDb::default();
    let imported = db.import(&file, "switch", false)?;

    assert_eq!(imported.added, 2);
    assert_eq!(imported.skipped, 2, "an entry needs both an ID and a name");
    assert_eq!(imported.total(), 4);

    assert!(db.titles.contains_key("switch:0400486024dec000"));
    assert_eq!(
        resolve_name(Some(&db), Launcher::Eden, "0400486024DEC000"),
        "The Legend of Zelda: Ocarina of Time",
        "the name reaches every emulator of the family"
    );

    Ok(())
}

#[test]
fn an_import_keeps_names_that_are_already_set_unless_told_otherwise() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("titles.json");
    fs::write(&file, r#"{ "1": { "id": "0400", "name": "New Name" } }"#)?;

    let mut db = TitleDb::default();
    db.set("switch", "0400", "My Name");

    let imported = db.import(&file, "switch", false)?;
    assert_eq!(imported.kept, 1);
    assert_eq!(imported.replaced, 0);
    assert_eq!(db.titles["switch:0400"], "My Name");

    let imported = db.import(&file, "switch", true)?;
    assert_eq!(imported.replaced, 1);
    assert_eq!(db.titles["switch:0400"], "New Name");

    Ok(())
}

#[test]
fn a_file_in_pandoras_own_shape_keeps_the_launchers_it_names() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("titles.json");
    fs::write(
        &file,
        r#"{ "titles": { "dolphin:gzle": "The Wind Waker", "switch:0400": "Switch Game" } }"#,
    )?;

    let mut db = TitleDb::default();
    let imported = db.import(&file, "switch", false)?;

    assert_eq!(imported.added, 2);
    assert_eq!(db.titles["dolphin:gzle"], "The Wind Waker");
    assert_eq!(db.titles["switch:0400"], "Switch Game");

    Ok(())
}

#[test]
fn an_import_refuses_what_it_cannot_read() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let mut db = TitleDb::default();

    let toml_file = temp.path().join("titles.toml");
    fs::write(&toml_file, "[titles]\n")?;
    let error = db.import(&toml_file, "switch", false).unwrap_err();
    assert!(error.to_string().contains("Pandora's own"));

    let empty = temp.path().join("empty.json");
    fs::write(&empty, "{}")?;
    assert!(db.import(&empty, "switch", false).is_err());

    let broken = temp.path().join("broken.json");
    fs::write(&broken, "not json")?;
    assert!(db.import(&broken, "switch", false).is_err());

    let huge = temp.path().join("huge.json");
    let file = fs::File::create(&huge)?;
    file.set_len(513 * 1024 * 1024)?;
    let error = db.import(&huge, "switch", false).unwrap_err();
    assert!(error.to_string().contains("larger than"));

    let folder = temp.path().join("folder");
    fs::create_dir(&folder)?;
    assert!(db.import(&folder, "switch", false).is_err());

    assert!(db.titles.is_empty(), "nothing was half-imported");

    Ok(())
}

#[test]
fn a_database_that_is_too_large_to_read_is_refused() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("titles.json");
    fs::File::create(&path)?.set_len(513 * 1024 * 1024)?;

    let error = load(&path).unwrap_err();
    assert!(error.to_string().contains("larger than"));
    Ok(())
}

#[test]
fn own_shape_import_respects_overwrite() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("titles.json");
    fs::write(
        &file,
        r#"{ "titles": { "dolphin:gzle": "New Name", "switch:0400": "Switch Game" } }"#,
    )?;

    let mut db = TitleDb::default();
    db.set("dolphin", "gzle", "My Name");

    let imported = db.import(&file, "switch", false)?;
    assert_eq!(imported.kept, 1);
    assert_eq!(imported.added, 1);
    assert_eq!(db.titles["dolphin:gzle"], "My Name");

    let imported = db.import(&file, "switch", true)?;
    assert_eq!(imported.replaced, 1);
    assert_eq!(imported.kept, 1);
    assert_eq!(db.titles["dolphin:gzle"], "New Name");

    Ok(())
}
