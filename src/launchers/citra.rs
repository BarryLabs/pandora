use crate::config::Config;
use crate::models::Game;
use anyhow::{Context, Result};
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn get_save_location(config: Option<&Config>) -> Option<PathBuf> {
    if let Ok(path) = std::env::var("CITRA_PATH") {
        let path = PathBuf::from(path);
        if validate_citra_path(&path) {
            return Some(path);
        }
    }

    if let Some(cfg) = config {
        if let Some(path) = &cfg.paths.citra {
            if validate_citra_path(path) {
                return Some(path.clone());
            }
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join("citra-emu")),
        dirs::home_dir().map(|h| h.join(".local/share/citra-emu")),
        dirs::home_dir().map(|h| h.join(".var/app/org.citra_emu.citra/data/citra-emu")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::data_dir().map(|d| d.join("Citra")),
            dirs::config_dir().map(|d| d.join("Citra")),
        ];
        for drive in 'D'..='Z' {
            c.push(Some(PathBuf::from(format!("{}:\\Citra", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Citra"))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    candidates
        .into_iter()
        .flatten()
        .find(|p| validate_citra_path(p))
}

fn validate_citra_path(path: &PathBuf) -> bool {
    path.join("sdmc").exists() || path.join("nand").exists()
}

pub fn list_citra(config: Option<&Config>) -> Result<()> {
    let games = find_citra_games(config)?;
    if games.is_empty() {
        println!("No Citra saves found...");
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

pub fn find_citra_games(config: Option<&Config>) -> Result<Vec<Game>> {
    let base = get_save_location(config)
        .context("Citra save directory not found. Try setting CITRA_PATH...")?;
    let mut games = vec![];

    let sdmc = base.join("sdmc");
    if sdmc.exists() {
        let n3ds = sdmc.join("Nintendo 3DS");
        if n3ds.exists() {
            for entry in WalkDir::new(&n3ds).min_depth(1).max_depth(10) {
                let entry = entry?;
                if entry.file_name() == "data" && entry.file_type().is_dir() {
                    let path = entry.path();
                    if let (Some(low), Some(high)) = (
                        path.parent().and_then(|p| p.file_name()),
                        path.parent()
                            .and_then(|p| p.parent())
                            .and_then(|p| p.file_name()),
                    ) {
                        let low_str = low.to_string_lossy();
                        let high_str = high.to_string_lossy();
                        if low_str.len() == 16 && high_str.len() == 16 {
                            games.push(Game {
                                name: format!("3DS_{}_{}", &high_str[..8], &low_str[..8]),
                                save_path: path.to_path_buf(),
                            });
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
                save_path: sdmc,
            });
        }
    }

    let nand = base.join("nand");
    if nand.exists() {
        games.push(Game {
            name: "3DS_NAND".to_string(),
            save_path: nand,
        });
    }

    let states = base.join("states");
    if states.exists() {
        let mut found_states = false;
        for entry in std::fs::read_dir(&states)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".cst") {
                found_states = true;
                let stem = name.trim_end_matches(".cst");
                games.push(Game {
                    name: format!("State_{}", stem),
                    save_path: entry.path(),
                });
            }
        }
        if !found_states {
            games.push(Game {
                name: "States".to_string(),
                save_path: states,
            });
        }
    }

    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(games)
}
