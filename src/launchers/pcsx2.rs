use crate::config::Config;
use crate::models::Game;
use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn get_save_location(config: Option<&Config>) -> Option<PathBuf> {
    if let Ok(path) = std::env::var("PCSX2_PATH") {
        let path = PathBuf::from(path);
        if path.join("memcards").exists() {
            return Some(path);
        }
    }

    if let Some(cfg) = config {
        if let Some(ref path) = cfg.paths.pcsx2 {
            if path.join("memcards").exists() {
                return Some(path.clone());
            }
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::config_dir().map(|d| d.join("PCSX2")),
        dirs::home_dir().map(|h| h.join(".config/PCSX2")),
        dirs::home_dir().map(|h| h.join(".var/app/net.pcsx2.PCSX2/config/PCSX2")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::document_dir().map(|d| d.join("PCSX2")),
            dirs::data_dir().map(|d| d.join("PCSX2")),
            Some(PathBuf::from("C:/Program Files/PCSX2")),
        ];
        for drive in 'D'..='Z' {
            c.push(Some(PathBuf::from(format!("{}:\\PCSX2", drive))));
            c.push(Some(PathBuf::from(format!("{}:\\Games\\PCSX2", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/PCSX2"))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    candidates
        .into_iter()
        .flatten()
        .find(|p| p.join("memcards").exists())
}

pub fn list_pcsx2(config: Option<&Config>) -> Result<()> {
    let games = find_pcsx2_games(config)?;
    if games.is_empty() {
        println!("No PCSX2 saves found...");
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

pub fn find_pcsx2_games(config: Option<&Config>) -> Result<Vec<Game>> {
    let base = get_save_location(config)
        .context("PCSX2 directory not found. Try setting PCSX2_PATH or adding to config file...")?;
    let mut games = vec![];

    let memcards = base.join("memcards");
    if memcards.exists() {
        for entry in std::fs::read_dir(&memcards)? {
            let entry = entry?;
            let path = entry.path();

            if entry.file_type()?.is_file() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".ps2") || name.ends_with(".mcr") || name.ends_with(".mcd") {
                    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&name);
                    games.push(Game {
                        name: format!("Memcard_{}", stem),
                        save_path: path,
                    });
                }
            } else if entry.file_type()?.is_dir() {
                let folder = entry.file_name().to_string_lossy().to_string();
                for sub in std::fs::read_dir(&path)? {
                    let sub = sub?;
                    if !sub.file_type()?.is_file() {
                        continue;
                    }
                    let sub_name = sub.file_name().to_string_lossy().to_string();
                    if sub_name.ends_with(".ps2") {
                        let stem = sub_name.trim_end_matches(".ps2");
                        games.push(Game {
                            name: format!("Memcard_{}_{}", folder, stem),
                            save_path: sub.path(),
                        });
                    }
                }
            }
        }
    }

    let sstates = base.join("sstates");
    if sstates.exists() {
        for entry in std::fs::read_dir(&sstates)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".p2s") {
                let stem = name.trim_end_matches(".p2s");
                games.push(Game {
                    name: format!("State_{}", stem),
                    save_path: entry.path(),
                });
            }
        }
    }

    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(games)
}
