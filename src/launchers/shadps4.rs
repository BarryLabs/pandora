use crate::config::Config;
use crate::models::Game;
use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn get_save_location(config: Option<&Config>) -> Option<PathBuf> {
    if let Ok(path) = std::env::var("SHADPS4_PATH") {
        let path = PathBuf::from(path);
        if path.join("user/savedata").exists() || path.join("savedata").exists() {
            return Some(path);
        }
    }

    if let Some(cfg) = config {
        if let Some(ref path) = cfg.paths.shadps4 {
            if path.join("user/savedata").exists() || path.join("savedata").exists() {
                return Some(path.clone());
            }
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join("shadPS4")),
        dirs::home_dir().map(|h| h.join(".local/share/shadPS4")),
        dirs::home_dir().map(|h| h.join(".var/app/net.shadps4.shadPS4/data/shadPS4")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::data_dir().map(|d| d.join("shadPS4")),
            dirs::document_dir().map(|d| d.join("shadPS4")),
            Some(PathBuf::from("C:/Program Files/shadPS4")),
            Some(PathBuf::from("C:/Program Files (x86)/shadPS4")),
        ];
        for drive in 'D'..='Z' {
            c.push(Some(PathBuf::from(format!("{}:\\shadPS4", drive))));
            c.push(Some(PathBuf::from(format!("{}:\\Games\\shadPS4", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/shadPS4"))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    candidates
        .into_iter()
        .flatten()
        .find(|p| p.join("user/savedata").exists() || p.join("savedata").exists())
}

pub fn list_shadps4(config: Option<&Config>) -> Result<()> {
    let games = find_shadps4_games(config)?;
    if games.is_empty() {
        println!("No shadPS4 saves found...");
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

pub fn find_shadps4_games(config: Option<&Config>) -> Result<Vec<Game>> {
    let base = get_save_location(config).context(
        "shadPS4 save directory not found. Try setting SHADPS4_PATH or adding to config file...",
    )?;
    let mut games = vec![];

    let saves = if base.join("user/savedata").exists() {
        base.join("user/savedata")
    } else {
        base.join("savedata")
    };

    if saves.exists() {
        for entry in std::fs::read_dir(&saves)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let serial = entry.file_name().to_string_lossy().to_string();
                if serial.len() >= 4 && serial.starts_with(|c: char| c.is_ascii_alphabetic()) {
                    games.push(Game {
                        name: format!("PS4_{}", serial),
                        save_path: entry.path(),
                    });
                }
            }
        }
    }

    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(games)
}
