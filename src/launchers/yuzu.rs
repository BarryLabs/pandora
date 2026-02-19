use crate::models::Game;
use anyhow::{Context, Result};
use dirs;
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn get_save_location() -> Option<PathBuf> {
    let path = dirs::data_dir()?.join("yuzu/nand/user/save");
    if path.exists() { Some(path) } else { None }
}

pub fn list_yuzu() -> Result<()> {
    for game in find_yuzu_games()? {
        println!("{} ({})", game.name, game.save_path.display());
    }
    Ok(())
}

pub fn find_yuzu_games() -> Result<Vec<Game>> {
    let save_root = dirs::data_dir()
        .context("No data dir")?
        .join("yuzu/nand/user/save");

    if !save_root.exists() {
        return Ok(vec![]);
    }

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
