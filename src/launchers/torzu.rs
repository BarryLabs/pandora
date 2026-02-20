use crate::models::Game;
use anyhow::{Context, Result};
use dirs;
use std::path::PathBuf;

pub fn get_save_location() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("TORZU_PATH") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join("torzu")),
        dirs::home_dir().map(|h| h.join(".local/share/torzu")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::data_dir().map(|d| d.join("torzu")),
            dirs::document_dir().map(|d| d.join("torzu")),
            Some(PathBuf::from("C:/Program Files/torzu/portable")),
        ];
        for drive in ['D', 'E', 'F'] {
            c.push(Some(PathBuf::from(format!("{}:\\torzu", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/torzu"))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    for candidate in candidates.iter().flatten() {
        if candidate.join("nand").exists() || candidate.join("sdmc").exists() {
            return Some(candidate.clone());
        }
    }

    if let Some(yuzu_path) = crate::launchers::yuzu::get_save_location() {
        if yuzu_path.join("nand").join("torzu").exists() {
            return Some(yuzu_path);
        }
    }

    None
}

fn get_nand_path(base: &PathBuf) -> PathBuf {
    base.join("nand/user/save")
}

pub fn list_torzu() -> Result<()> {
    for game in find_torzu_games()? {
        println!("{} ({})", game.name, game.save_path.display());
    }
    Ok(())
}

pub fn find_torzu_games() -> Result<Vec<Game>> {
    let base_path = get_save_location().context("Torzu not found")?;
    let mut games = vec![];

    let nand_saves = get_nand_path(&base_path);
    if nand_saves.exists() {
        for entry in std::fs::read_dir(&nand_saves)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let title_id = entry.file_name().to_string_lossy().to_string();
                games.push(Game {
                    name: format!("Torzu_{}", title_id),
                    save_path: entry.path(),
                });
            }
        }
    }

    games.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(games)
}
