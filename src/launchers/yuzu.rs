use crate::models::Game;
use anyhow::{Context, Result};
use dirs;
use std::path::PathBuf;

pub fn get_save_location() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("YUZU_PATH") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join("yuzu")),
        dirs::home_dir().map(|h| h.join(".local/share/yuzu")),
        dirs::home_dir().map(|h| h.join(".var/app/org.yuzu_emu.yuzu/data/yuzu")),
        dirs::home_dir().map(|h| h.join(".var/app/yuzu.flatpak.data/data/yuzu")),
        dirs::home_dir().map(|h| h.join("snap/yuzu/current/.local/share/yuzu")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::data_dir().map(|d| d.join("yuzu")),
            dirs::document_dir().map(|d| d.join("yuzu")),
            Some(PathBuf::from("C:/Program Files/yuzu/portable")),
            Some(PathBuf::from("C:/ProgramData/yuzu")),
        ];
        for drive in ['D', 'E', 'F'] {
            c.push(Some(PathBuf::from(format!("{}:\\yuzu", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/yuzu"))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    for candidate in candidates.iter().flatten() {
        if candidate.join("nand").exists() || candidate.join("sdmc").exists() {
            return Some(candidate.clone());
        }
    }
    None
}

fn get_nand_path(base: &PathBuf) -> PathBuf {
    base.join("nand/user/save")
}

pub fn list_yuzu() -> Result<()> {
    for game in find_yuzu_games()? {
        println!("{} ({})", game.name, game.save_path.display());
    }
    Ok(())
}

pub fn find_yuzu_games() -> Result<Vec<Game>> {
    let base_path = get_save_location().context("Yuzu not found")?;
    let mut games = vec![];

    let nand_saves = get_nand_path(&base_path);
    if nand_saves.exists() {
        for entry in std::fs::read_dir(&nand_saves)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let title_id = entry.file_name().to_string_lossy().to_string();
                games.push(Game {
                    name: format!("Yuzu_{}", title_id),
                    save_path: entry.path(),
                });
            }
        }
    }

    games.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(games)
}
