use crate::config::Config;
use crate::models::Game;
use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn get_save_location(config: Option<&Config>) -> Option<PathBuf> {
    if let Ok(path) = std::env::var("DOLPHIN_PATH") {
        let path = PathBuf::from(path);
        if path.join("GC").exists() || path.join("Wii").exists() {
            return Some(path);
        }
    }

    if let Some(cfg) = config {
        if let Some(ref path) = cfg.paths.dolphin {
            if path.join("GC").exists() || path.join("Wii").exists() {
                return Some(path.clone());
            }
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join("dolphin-emu")),
        dirs::home_dir().map(|h| h.join(".local/share/dolphin-emu")),
        dirs::home_dir().map(|h| h.join(".var/app/org.DolphinEmu.dolphin-emu/data/dolphin-emu")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::document_dir().map(|d| d.join("Dolphin Emulator")),
            dirs::data_dir().map(|d| d.join("dolphin-emu")),
        ];
        for drive in 'D'..='Z' {
            c.push(Some(PathBuf::from(format!("{}:\\Dolphin Emulator", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Dolphin"))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    candidates
        .into_iter()
        .flatten()
        .find(|p| p.join("GC").exists() || p.join("Wii").exists())
}

pub fn list_dolphin(config: Option<&Config>) -> Result<()> {
    let games = find_dolphin_games(config)?;
    if games.is_empty() {
        println!("No Dolphin saves found...");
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

pub fn find_dolphin_games(config: Option<&Config>) -> Result<Vec<Game>> {
    let base = get_save_location(config).context(
        "Dolphin save directory not found. Try setting DOLPHIN_PATH or adding to config file...",
    )?;
    let mut games = vec![];

    let gc = base.join("GC");
    if gc.exists() {
        for region in std::fs::read_dir(&gc)? {
            let region = region?;
            if !region.file_type()?.is_dir() {
                continue;
            }
            let region_path = region.path();
            let region_name = region.file_name().to_string_lossy().to_string();

            if region_name.starts_with("Card ") {
                games.push(Game {
                    name: format!("GC_{}", region_name.replace(' ', "_")),
                    save_path: region_path,
                });
            } else {
                for card in std::fs::read_dir(&region_path)? {
                    let card = card?;
                    if !card.file_type()?.is_dir() {
                        continue;
                    }
                    let card_name = card.file_name().to_string_lossy().to_string();
                    if card_name.starts_with("Card ") {
                        games.push(Game {
                            name: format!("GC_{}_{}", region_name, card_name.replace(' ', "_")),
                            save_path: card.path(),
                        });
                    }
                }
            }
        }
    }

    let gba = base.join("GBA");
    if gba.exists() {
        let gba_saves = if gba.join("Saves").exists() {
            gba.join("Saves")
        } else {
            gba
        };
        for entry in std::fs::read_dir(&gba_saves)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".sav") || name.ends_with(".srm") {
                let stem = name.split('.').next().unwrap_or(&name);
                games.push(Game {
                    name: format!("GBA_{}", stem),
                    save_path: entry.path(),
                });
            }
        }
    }

    let wii = base.join("Wii/title");
    if wii.exists() {
        for high in std::fs::read_dir(&wii)? {
            let high = high?;
            if !high.file_type()?.is_dir() {
                continue;
            }
            let high_name = high.file_name().to_string_lossy().to_string();
            for low in std::fs::read_dir(high.path())? {
                let low = low?;
                if !low.file_type()?.is_dir() {
                    continue;
                }
                let low_name = low.file_name().to_string_lossy().to_string();
                games.push(Game {
                    name: format!("Wii_{}{}", high_name, low_name),
                    save_path: low.path(),
                });
            }
        }
    }

    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(games)
}
