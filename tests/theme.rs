//! Theme selection and persistence. These tests set `PANDORA_CONFIG_PATH`, so
//! they live in their own test binary to avoid clashing with other tests.

use pandora::config::Config;
use pandora::tui::theme::ThemeName;
use std::fs;

#[test]
fn theme_defaults_to_pastel() {
    let config = Config::default();
    assert_eq!(config.ui.theme, ThemeName::Pastel);
}

#[test]
fn theme_names_parse_from_config_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");

    fs::write(&path, "[ui]\ntheme = \"dracula\"\n").unwrap();
    assert_eq!(
        Config::from_file(&path).unwrap().ui.theme,
        ThemeName::Dracula
    );

    fs::write(&path, "[ui]\ntheme = \"catppuccin-mocha\"\n").unwrap();
    assert_eq!(
        Config::from_file(&path).unwrap().ui.theme,
        ThemeName::CatppuccinMocha
    );
}

#[test]
fn unknown_theme_name_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, "[ui]\ntheme = \"neon\"\n").unwrap();

    assert!(Config::from_file(&path).is_err());
}

#[test]
fn next_cycles_through_every_theme_and_wraps() {
    let mut theme = ThemeName::Pastel;
    let mut seen = Vec::new();
    for _ in 0..ThemeName::ALL.len() {
        seen.push(theme);
        theme = theme.next();
    }
    assert_eq!(theme, ThemeName::Pastel, "should wrap back to the start...");
    assert_eq!(seen, ThemeName::ALL.to_vec());
}

#[test]
fn palettes_differ_between_themes() {
    let palettes: Vec<_> = ThemeName::ALL.iter().map(|t| t.palette()).collect();
    assert_ne!(palettes[0], palettes[1]);
    assert_ne!(palettes[1], palettes[2]);
    assert_ne!(palettes[0], palettes[2]);
}

#[test]
fn saved_theme_is_read_back_and_other_settings_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let backup = dir.path().join("backups");
    fs::write(
        &path,
        format!(
            "[paths]\nbackup_dir = \"{}\"\n\n[backup]\nretention_count = 4\n",
            backup.display()
        ),
    )
    .unwrap();

    unsafe { std::env::set_var("PANDORA_CONFIG_PATH", &path) };

    Config::save_theme(ThemeName::CatppuccinMocha).unwrap();

    let reloaded = Config::load().unwrap();
    unsafe { std::env::remove_var("PANDORA_CONFIG_PATH") };

    assert_eq!(reloaded.ui.theme, ThemeName::CatppuccinMocha);
    assert_eq!(reloaded.backup.retention_count, Some(4));
    assert_eq!(reloaded.paths.backup_dir.as_deref(), Some(backup.as_path()));
    assert!(!dir.path().join("config.toml.tmp").exists());
    let text = fs::read_to_string(&path).unwrap();
    assert!(
        !text.contains("default_encrypt"),
        "defaults should not be written..."
    );
}
