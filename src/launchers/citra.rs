use crate::models::Game;
use anyhow::{Context, Result};
use dirs;
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn get_save_location() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("CITRA_PATH") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join("citra-emu")),
        dirs::home_dir().map(|h| h.join(".local/share/citra-emu")),
        dirs::home_dir().map(|h| h.join(".var/app/org.citra_emu.citra/data/citra-emu")),
        dirs::home_dir().map(|h| h.join(".var/app/io.github.citra_emu.citra/data/citra-emu")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::data_dir().map(|d| d.join("Citra")),
            dirs::config_dir().map(|d| d.join("Citra")),
            dirs::home_dir().map(|h| h.join("AppData/Roaming/Citra")),
            Some(PathBuf::from("C:/Citra")),
        ];
        for drive in ['D', 'E', 'F', 'G'] {
            c.push(Some(PathBuf::from(format!("{}:\\Citra", drive))));
            c.push(Some(PathBuf::from(format!("{}:\\Games\\Citra", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [
        dirs::home_dir().map(|h| h.join("Library/Application Support/Citra")),
        dirs::data_dir().map(|d| d.join("Citra")),
    ];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    for candidate in candidates.iter().flatten() {
        if candidate.join("sdmc").exists() || candidate.join("nand").exists() {
            return Some(candidate.clone());
        }
    }
    None
}

pub fn list_citra() -> Result<()> {
    let games = find_citra_games()?;
    if games.is_empty() {
        println!("No Citra saves found.");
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

pub fn find_citra_games() -> Result<Vec<Game>> {
    let base = get_save_location().context("Citra not found")?;
    let mut games = vec![];

    let sdmc_path = base.join("sdmc");
    if sdmc_path.exists() {
        let n3ds_path = sdmc_path.join("Nintendo 3DS");

        if n3ds_path.exists() {
            for entry in WalkDir::new(&n3ds_path).min_depth(1).max_depth(10) {
                let entry = entry?;
                if entry.file_name() == "data" && entry.file_type().is_dir() {
                    let path = entry.path();

                    if let Some(low_id) = path.parent().and_then(|p| p.file_name()) {
                        let low = low_id.to_string_lossy();
                        if low.len() == 8 && low.chars().all(|c| c.is_ascii_hexdigit()) {
                            if let Some(high_id) = path
                                .parent()
                                .and_then(|p| p.parent())
                                .and_then(|p| p.file_name())
                            {
                                let high = high_id.to_string_lossy();
                                if high.len() == 8 && high.chars().all(|c| c.is_ascii_hexdigit()) {
                                    let title_id =
                                        format!("{}_{}", high.to_uppercase(), low.to_uppercase());
                                    games.push(Game {
                                        name: format!("3DS_{}", title_id),
                                        save_path: path.to_path_buf(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        if !games
            .iter()
            .any(|g| g.name.starts_with("3DS_") && g.name.len() > 8)
        {
            games.push(Game {
                name: "3DS_SDMC".to_string(),
                save_path: sdmc_path,
            });
        }
    }

    let nand_path = base.join("nand");
    if nand_path.exists() {
        games.push(Game {
            name: "3DS_NAND".to_string(),
            save_path: nand_path,
        });
    }

    let states_path = base.join("states");
    if states_path.exists() {
        for entry in std::fs::read_dir(&states_path)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }

            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("Citra_") && (name.ends_with(".cst") || name.contains(".cst")) {
                let stem = name.split('.').next().unwrap_or(&name);
                games.push(Game {
                    name: format!("3DS_State_{}", stem.strip_prefix("Citra_").unwrap_or(stem)),
                    save_path: entry.path(),
                });
            }
        }

        if games.iter().all(|g| !g.name.starts_with("3DS_State_")) {
            games.push(Game {
                name: "3DS_States".to_string(),
                save_path: states_path,
            });
        }
    }

    games.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(games)
}
