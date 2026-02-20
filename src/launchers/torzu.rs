use crate::models::Game;
use anyhow::{Context, Result};
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn get_save_location() -> Option<PathBuf> {
    let candidates = [
        dirs::data_dir().map(|d| d.join("torzu/nand/user/save")),
        dirs::home_dir().map(|h| h.join(".local/share/torzu/nand/user/save")),
        dirs::home_dir().map(|h| h.join(".var/app/org.torzu.Torzu/data/torzu/nand/user/save")), // Flatpak
    ];

    for candidate in candidates.iter().flatten() {
        if candidate.exists() {
            return Some(candidate.to_path_buf());
        }
    }
    None
}

pub fn list_torzu() -> Result<()> {
    for game in find_torzu_games()? {
        println!("{} ({})", game.name, game.save_path.display());
    }
    Ok(())
}

pub fn find_torzu_games() -> Result<Vec<Game>> {
    let save_root = get_save_location().context("Torzu save directory not found")?;

    let mut games = vec![];
    for entry in WalkDir::new(&save_root).min_depth(1).max_depth(1) {
        let entry = entry?;
        if entry.file_type().is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            games.push(Game {
                name,
                save_path: entry.path().to_path_buf(),
            });
        }
    }
    Ok(games)
}
