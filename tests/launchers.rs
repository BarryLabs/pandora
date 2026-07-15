use pandora::cli::Launcher;
use pandora::config::{Config, EmulatorPaths};
use std::fs;

#[test]
fn yuzu_find_games_detects_save_folders() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("YUZU_PATH") };

    let temp = tempfile::tempdir()?;
    let save_root = temp.path().join("yuzu/nand/user/save/0100000000010000");
    fs::create_dir_all(&save_root)?;
    fs::write(save_root.join("data.bin"), "save")?;

    let config = Config {
        paths: EmulatorPaths {
            yuzu: Some(temp.path().join("yuzu")),
            ..Default::default()
        },
        ..Default::default()
    };

    let games = Launcher::Yuzu.find_games(Some(&config))?;

    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Switch_0100000000010000");
    assert!(games[0].save_path.is_dir());

    Ok(())
}

#[test]
fn yuzu_find_games_returns_empty_when_no_saves() -> anyhow::Result<()> {
    unsafe { std::env::remove_var("YUZU_PATH") };

    let temp = tempfile::tempdir()?;
    let saves_dir = temp.path().join("yuzu/nand/user/save");
    fs::create_dir_all(&saves_dir)?;

    let config = Config {
        paths: EmulatorPaths {
            yuzu: Some(temp.path().join("yuzu")),
            ..Default::default()
        },
        ..Default::default()
    };

    let games = Launcher::Yuzu.find_games(Some(&config))?;

    assert!(games.is_empty());

    Ok(())
}
