use crate::config::Config;
use crate::models::Game;
use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn get_save_location(config: Option<&Config>) -> Option<PathBuf> {
    if let Ok(path) = std::env::var("YUZU_PATH") {
        let path = PathBuf::from(path);
        if path.join("nand/user/save").exists() {
            return Some(path);
        }
    }

    if let Some(cfg) = config {
        if let Some(ref path) = cfg.paths.yuzu {
            if path.join("nand/user/save").exists() {
                return Some(path.clone());
            }
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join("yuzu")),
        dirs::home_dir().map(|h| h.join(".local/share/yuzu")),
        dirs::home_dir().map(|h| h.join(".var/app/org.yuzu_emu.yuzu/data/yuzu")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::data_dir().map(|d| d.join("yuzu")),
            dirs::document_dir().map(|d| d.join("yuzu")),
        ];
        for drive in 'D'..='Z' {
            c.push(Some(PathBuf::from(format!("{}:\\yuzu", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/yuzu"))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    candidates
        .into_iter()
        .flatten()
        .find(|p| p.join("nand/user/save").exists())
}

pub fn list_yuzu(config: Option<&Config>) -> Result<()> {
    let games = find_yuzu_games(config)?;
    if games.is_empty() {
        println!("No Yuzu saves found...");
    } else {
        for game in games {
            let tag = if game.save_path.is_file() {
                "[file]"
            } else {
                "[dir]"
            };
            println!("{} {} ({})", game.name, tag, game.save_path.display());
        }
    }
    Ok(())
}

pub fn find_yuzu_games(config: Option<&Config>) -> Result<Vec<Game>> {
    let base = get_save_location(config).context(
        "Yuzu save directory not found. Try setting YUZU_PATH or adding to config file...",
    )?;
    let mut games = vec![];

    let saves = base.join("nand/user/save");
    if saves.exists() {
        for entry in std::fs::read_dir(&saves)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let title_id = entry.file_name().to_string_lossy().to_string();
                games.push(Game {
                    name: format!("Switch_{}", title_id),
                    save_path: entry.path(),
                });
            }
        }
    }

    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(games)
}
