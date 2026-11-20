#![allow(unsafe_code)] // `std::env::set_var` is unsafe in edition 2024.

use pandora_core::config::Config;
use std::fs;
use std::path::PathBuf;
use tempfile::tempdir;

#[test]
fn config_from_file_parses_paths_and_settings() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("pandora.toml");

    fs::write(
        &path,
        r#"
[paths]
cemu = "/games/cemu"
backup_dir = "/backups"

[backup]
compression_level = 3
pre_restore_backup = false

[encryption]
argon_memory = 32768
"#,
    )?;

    let config = Config::from_file(&path)?;

    assert_eq!(config.paths.cemu, Some(PathBuf::from("/games/cemu")));
    assert_eq!(config.paths.backup_dir, Some(PathBuf::from("/backups")));
    assert_eq!(config.backup.compression_level, 3);
    assert!(!config.backup.pre_restore_backup);
    assert_eq!(config.encryption.argon_memory, 32768);

    Ok(())
}

#[test]
fn config_from_file_uses_defaults_for_missing_fields() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("pandora.toml");

    fs::write(
        &path,
        r#"[paths]
steam = "/steam"
"#,
    )?;

    let config = Config::from_file(&path)?;

    assert_eq!(config.paths.steam, Some(PathBuf::from("/steam")));
    assert!(config.paths.cemu.is_none());
    assert_eq!(config.backup.compression_level, 6);
    assert!(config.backup.pre_restore_backup);

    Ok(())
}

#[test]
fn config_path_respects_pandora_config_path_env() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("custom.toml");

    unsafe { std::env::set_var("PANDORA_CONFIG_PATH", &path) };
    let resolved = Config::path()?;
    unsafe { std::env::remove_var("PANDORA_CONFIG_PATH") };

    assert_eq!(resolved, path);

    Ok(())
}

#[test]
fn env_path_prefers_current_name_and_falls_back_to_old_name() {
    use pandora_core::config::env_path;
    use std::path::PathBuf;

    let (new, old) = ("PANDORA_TEST_ENV_NEW", "PANDORA_TEST_ENV_OLD");
    unsafe {
        std::env::remove_var(new);
        std::env::set_var(old, "/old");
    }
    assert_eq!(env_path(&[new, old]), Some(PathBuf::from("/old")));

    unsafe { std::env::set_var(new, "/new") };
    assert_eq!(env_path(&[new, old]), Some(PathBuf::from("/new")));

    // An empty value counts as unset.
    unsafe { std::env::set_var(new, "") };
    assert_eq!(env_path(&[new, old]), Some(PathBuf::from("/old")));

    unsafe {
        std::env::remove_var(new);
        std::env::remove_var(old);
    }
    assert_eq!(env_path(&[new, old]), None);
}

#[test]
fn the_title_database_next_to_the_config_file_is_read() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("config.toml");
    fs::write(&path, "[paths]\n")?;

    fs::write(
        dir.path().join("titles.toml"),
        r#"[titles]
"steam:730" = "Counter-Strike 2"
"#,
    )?;
    let config = Config::from_file(&path)?;
    let db = config.title_db.as_ref().expect("A title database...");
    assert_eq!(
        db.name(pandora_core::cli::Launcher::Steam, "730"),
        Some("Counter-Strike 2")
    );

    // The JSON form works too.
    fs::remove_file(dir.path().join("titles.toml"))?;
    fs::write(
        dir.path().join("titles.json"),
        r#"{"titles":{"steam:730":"Counter-Strike 2"}}"#,
    )?;
    let config = Config::from_file(&path)?;
    let db = config.title_db.as_ref().expect("A title database...");
    assert_eq!(
        db.name(pandora_core::cli::Launcher::Steam, "730"),
        Some("Counter-Strike 2")
    );

    Ok(())
}

#[test]
fn settings_can_be_changed_without_an_editor() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("config.toml");

    fs::write(&path, "[backup]\nretention_count = 2\n")?;

    Config::set_value_at(&path, "backup.retention_count", "7")?;
    Config::set_value_at(&path, "ui.theme", "\"dracula\"")?;
    Config::set_value_at(&path, "paths.steam", "\"/games/steam\"")?;

    let value = Config::get_value_at(&path, "backup.retention_count")?;
    assert_eq!(value.and_then(|v| v.as_integer()), Some(7));

    let theme = Config::get_value_at(&path, "ui.theme")?;
    assert_eq!(
        theme.and_then(|v| v.as_str().map(str::to_string)),
        Some("dracula".to_string())
    );

    let steam = Config::get_value_at(&path, "paths.steam")?;
    assert_eq!(
        steam.and_then(|v| v.as_str().map(str::to_string)),
        Some("/games/steam".to_string())
    );

    // The other settings are still there.
    assert!(Config::unset_value_at(&path, "backup.retention_count")?);
    assert!(Config::get_value_at(&path, "backup.retention_count")?.is_none());
    assert!(!Config::unset_value_at(&path, "backup.retention_count")?);

    let reloaded = Config::from_file(&path)?;
    assert_eq!(reloaded.backup.retention_count, None);
    assert_eq!(reloaded.ui.theme, pandora_core::theme::ThemeName::Dracula);

    Ok(())
}

#[test]
fn where_the_user_was_can_be_remembered() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("config.toml");
    fs::write(&path, "[ui]\n")?;

    Config::save_position_at(&path, Some("steam".to_string()), Some("Hades".to_string()))?;

    let config = Config::from_file(&path)?;
    assert_eq!(config.ui.last_launcher.as_deref(), Some("steam"));
    assert_eq!(config.ui.last_game.as_deref(), Some("Hades"));

    Ok(())
}

#[test]
fn a_span_of_time_is_understood() {
    use pandora_core::cli::Span;
    use std::str::FromStr;

    assert_eq!(
        Span::from_str("7d").unwrap().0,
        std::time::Duration::from_secs(7 * 24 * 60 * 60)
    );
    assert_eq!(
        Span::from_str("2w").unwrap().0,
        std::time::Duration::from_secs(2 * 7 * 24 * 60 * 60)
    );
    assert_eq!(
        Span::from_str("12h").unwrap().0,
        std::time::Duration::from_secs(12 * 60 * 60)
    );
    assert_eq!(
        Span::from_str("30m").unwrap().0,
        std::time::Duration::from_secs(30 * 60)
    );

    // A plain number is a number of days.
    assert_eq!(
        Span::from_str("3").unwrap().0,
        std::time::Duration::from_secs(3 * 24 * 60 * 60)
    );

    assert!(Span::from_str("").is_err());
    assert!(Span::from_str("1x").is_err());
    assert!(Span::from_str("soon").is_err());
}

/// The settings can say where a game's saves are.
#[test]
fn the_saves_setting_points_pandora_at_the_saves() -> anyhow::Result<()> {
    use pandora_core::cli::Launcher;

    let dir = tempdir()?;
    let path = dir.path().join("config.toml");
    let saves = dir.path().join("the/saves");

    fs::write(
        &path,
        format!("[saves]\n\"lutris:Some Game\" = \"{}\"\n", saves.display()),
    )?;

    let config = Config::from_file(&path)?;

    // A game the launcher knows nothing about is added.
    let games = Launcher::Lutris.find_games(Some(&config))?;
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Some Game");
    assert_eq!(games[0].save_path, saves);

    Ok(())
}

/// The setting is written the way TOML wants it.
#[test]
fn a_save_setting_can_be_changed_without_an_editor() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("config.toml");
    fs::write(&path, "")?;

    Config::set_value_at(&path, "saves.lutris:Some Game", "/tmp/somewhere")?;

    let text = fs::read_to_string(&path)?;
    assert!(
        text.contains("\"lutris:Some Game\" = \"/tmp/somewhere\""),
        "the setting was written as: {text}"
    );

    // A number is still read as a number.
    Config::set_value_at(&path, "backup.retention_count", "5")?;
    let config = Config::from_file(&path)?;
    assert_eq!(config.backup.retention_count, Some(5));

    Ok(())
}
