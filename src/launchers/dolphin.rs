use crate::models::Game;
use anyhow::{Context, Result};
use dirs;
use std::path::PathBuf;

pub fn get_save_location() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("DOLPHIN_PATH") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join("dolphin-emu")),
        dirs::home_dir().map(|h| h.join(".local/share/dolphin-emu")),
        dirs::home_dir().map(|h| h.join(".var/app/org.DolphinEmu.dolphin-emu/data/dolphin-emu")),
        dirs::home_dir().map(|h| h.join("snap/dolphin-emulator/current/.local/share/dolphin-emu")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::document_dir().map(|d| d.join("Dolphin Emulator")),
            dirs::data_dir().map(|d| d.join("dolphin-emu")),
        ];
        for drive in ['D', 'E', 'F', 'G'] {
            c.push(Some(PathBuf::from(format!("{}:\\Dolphin Emulator", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Dolphin"))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    for candidate in candidates.iter().flatten() {
        if candidate.exists()
            && (candidate.join("GC").exists()
                || candidate.join("GBA").exists()
                || candidate.join("Wii").exists())
        {
            return Some(candidate.clone());
        }
    }
    None
}

pub fn list_dolphin() -> Result<()> {
    for game in find_dolphin_games()? {
        let type_tag = if game.save_path.is_file() {
            "[file]"
        } else {
            "[dir]"
        };
        println!("{} {} ({})", game.name, type_tag, game.save_path.display());
    }
    Ok(())
}

pub fn find_dolphin_games() -> Result<Vec<Game>> {
    let base = get_save_location().context("Dolphin not found")?;
    let mut games = vec![];

    let gc_path = base.join("GC");
    if gc_path.exists() {
        for region_entry in std::fs::read_dir(&gc_path)? {
            let region_entry = region_entry?;
            if !region_entry.file_type()?.is_dir() {
                continue;
            }

            let region_path = region_entry.path();
            let region_name = region_entry.file_name().to_string_lossy().to_string();

            if region_name.starts_with("Card ") {
                let clean = region_name.replace(" ", "_");
                games.push(Game {
                    name: format!("GC_{}", clean),
                    save_path: region_path,
                });
                continue;
            }

            for card_entry in std::fs::read_dir(&region_path)? {
                let card_entry = card_entry?;
                if !card_entry.file_type()?.is_dir() {
                    continue;
                }

                let card_name = card_entry.file_name().to_string_lossy().to_string();
                if card_name.starts_with("Card ") {
                    let clean = card_name.replace(" ", "_");
                    games.push(Game {
                        name: format!("GC_{}_{}", region_name, clean),
                        save_path: card_entry.path(),
                    });
                }
            }
        }
    }

    let gba_path = base.join("GBA");
    if gba_path.exists() {
        let gba_saves = gba_path.join("Saves");
        let gba_scan_path = if gba_saves.exists() {
            gba_saves
        } else {
            gba_path
        };

        for entry in std::fs::read_dir(&gba_scan_path)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }

            let fname = entry.file_name().to_string_lossy().to_string();

            if fname.ends_with(".sav") || fname.ends_with(".srm") || fname.ends_with(".save") {
                let stem = fname
                    .strip_suffix(".sav")
                    .or_else(|| fname.strip_suffix(".srm"))
                    .or_else(|| fname.strip_suffix(".save"))
                    .unwrap_or(&fname);

                games.push(Game {
                    name: format!("GBA_{}", stem),
                    save_path: entry.path(),
                });
            }
        }
    }

    let wii_path = base.join("Wii/title");
    if wii_path.exists() {
        for high in std::fs::read_dir(&wii_path)? {
            let high = high?;
            if !high.file_type()?.is_dir() {
                continue;
            }

            for low in std::fs::read_dir(high.path())? {
                let low = low?;
                if !low.file_type()?.is_dir() {
                    continue;
                }

                let title_id = format!(
                    "{}{}",
                    high.file_name().to_string_lossy(),
                    low.file_name().to_string_lossy()
                );

                games.push(Game {
                    name: format!("Wii_{}", title_id),
                    save_path: low.path(),
                });
            }
        }
    }

    games.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(games)
}
