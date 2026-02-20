use crate::models::Game;
use anyhow::{Context, Result};
use dirs;
use std::collections::HashSet;
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn get_save_location() -> Option<PathBuf> {
    let candidates = [
        dirs::document_dir().map(|d| d.join("Dolphin Emulator")),
        dirs::data_dir().map(|d| d.join("dolphin-emu")),
        dirs::home_dir().map(|d| d.join("Library/Application Support/Dolphin")),
    ];

    for candidate in candidates.iter().flatten() {
        if candidate.join("GC").exists() || candidate.join("Wii").exists() {
            return Some(candidate.clone());
        }
    }
    None
}

pub fn list_dolphin() -> Result<()> {
    for game in find_dolphin_games()? {
        let type_indicator = if game.save_path.is_file() {
            "[raw]"
        } else {
            "[dir]"
        };
        println!(
            "{} {} ({})",
            game.name,
            type_indicator,
            game.save_path.display()
        );
    }
    Ok(())
}

pub fn find_dolphin_games() -> Result<Vec<Game>> {
    let base_path = get_save_location().context("Dolphin save directory not found")?;
    let mut games = vec![];
    let mut seen_paths = HashSet::new();

    let gc_path = base_path.join("GC");
    if gc_path.exists() {
        for entry in WalkDir::new(&gc_path).min_depth(1).max_depth(2) {
            let entry = entry?;
            let path = entry.path();

            if entry.file_type().is_file()
                && path.extension().map(|e| e == "raw").unwrap_or(false)
                && entry.file_name() != "SRAM.raw"
            {
                if seen_paths.insert(path.to_path_buf()) {
                    let name = format!("GC_{}", entry.file_name().to_string_lossy());
                    games.push(Game {
                        name,
                        save_path: path.to_path_buf(),
                    });
                }
            }
        }

        for entry in WalkDir::new(&gc_path).min_depth(1) {
            let entry = entry?;

            if entry.file_type().is_file() && entry.file_name() == "SRAM.raw" {
                let card_dir = entry
                    .path()
                    .parent()
                    .context("Invalid SRAM.raw location")?
                    .to_path_buf();

                if !seen_paths.insert(card_dir.clone()) {
                    continue;
                }

                let relative = card_dir.strip_prefix(&gc_path).unwrap_or(&card_dir);
                let name = format!(
                    "GC_{}",
                    relative
                        .to_string_lossy()
                        .replace("\\", "_")
                        .replace("/", "_")
                );

                games.push(Game {
                    name,
                    save_path: card_dir,
                });
            }
        }
    }

    let wii_path = base_path.join("Wii/title");
    if wii_path.exists() {
        for high_dir in WalkDir::new(&wii_path).min_depth(1).max_depth(1) {
            let high_dir = high_dir?;
            if !high_dir.file_type().is_dir() {
                continue;
            }

            for low_dir in WalkDir::new(high_dir.path()).min_depth(1).max_depth(1) {
                let low_dir = low_dir?;
                if !low_dir.file_type().is_dir() {
                    continue;
                }

                let title_id = format!(
                    "{}{}",
                    high_dir.file_name().to_string_lossy(),
                    low_dir.file_name().to_string_lossy()
                );

                games.push(Game {
                    name: format!("Wii_{}", title_id),
                    save_path: low_dir.path().to_path_buf(),
                });
            }
        }
    }

    Ok(games)
}
