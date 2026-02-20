use crate::models::Game;
use anyhow::{Context, Result};
use dirs;
use std::path::PathBuf;

pub fn get_save_location() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("PCSX2_PATH") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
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
            Some(PathBuf::from("C:/Program Files (x86)/PCSX2")),
            Some(PathBuf::from("C:/PCSX2")),
        ];
        for drive in ['D', 'E', 'F', 'G'] {
            c.push(Some(PathBuf::from(format!("{}:\\PCSX2", drive))));
            c.push(Some(PathBuf::from(format!(
                "{}:\\Program Files\\PCSX2",
                drive
            ))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [
        dirs::home_dir().map(|h| h.join("Library/Application Support/PCSX2")),
        dirs::config_dir().map(|d| d.join("PCSX2")),
    ];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    for candidate in candidates.iter().flatten() {
        if candidate.join("memcards").exists() || candidate.join("inis").exists() {
            return Some(candidate.clone());
        }
    }
    None
}

pub fn list_pcsx2() -> Result<()> {
    let games = find_pcsx2_games()?;
    if games.is_empty() {
        println!("No PCSX2 saves found.");
    } else {
        for game in games {
            let type_tag = if game.save_path.is_file() {
                "[file]"
            } else {
                "[dir]"
            };
            println!("{} {} ({})", game.name, type_tag, game.save_path.display());
        }
    }
    Ok(())
}

pub fn find_pcsx2_games() -> Result<Vec<Game>> {
    let base = get_save_location().context("PCSX2 not found")?;
    let mut games = vec![];

    let memcards_path = base.join("memcards");
    if memcards_path.exists() {
        for entry in std::fs::read_dir(&memcards_path)? {
            let entry = entry?;
            let path = entry.path();

            if entry.file_type()?.is_file() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".ps2") || name.ends_with(".mcr") || name.ends_with(".mcd") {
                    let stem = name
                        .strip_suffix(".ps2")
                        .or_else(|| name.strip_suffix(".mcr"))
                        .or_else(|| name.strip_suffix(".mcd"))
                        .unwrap_or(&name);
                    games.push(Game {
                        name: format!("PS2_Memcard_{}", stem),
                        save_path: path,
                    });
                }
            } else if entry.file_type()?.is_dir() {
                let folder_name = entry.file_name().to_string_lossy().to_string();
                for sub_entry in std::fs::read_dir(&path)? {
                    let sub_entry = sub_entry?;
                    if !sub_entry.file_type()?.is_file() {
                        continue;
                    }
                    let sub_name = sub_entry.file_name().to_string_lossy().to_string();
                    if sub_name.ends_with(".ps2") {
                        let stem = sub_name.strip_suffix(".ps2").unwrap_or(&sub_name);
                        games.push(Game {
                            name: format!("PS2_Memcard_{}_{}", folder_name, stem),
                            save_path: sub_entry.path(),
                        });
                    }
                }
            }
        }
    }

    let sstates_path = base.join("sstates");
    if sstates_path.exists() {
        for entry in std::fs::read_dir(&sstates_path)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }

            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".p2s") || name.ends_with(".p2s.backup") {
                let stem = name.split('.').next().unwrap_or(&name);
                games.push(Game {
                    name: format!("PS2_Savestate_{}", stem),
                    save_path: entry.path(),
                });
            }
        }
    }

    let cheats_path = base.join("cheats");
    if cheats_path.exists() && cheats_path.read_dir()?.count() > 0 {
        games.push(Game {
            name: "PS2_Cheats".to_string(),
            save_path: cheats_path,
        });
    }

    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(games)
}
