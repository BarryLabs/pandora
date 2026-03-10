use crate::config::Config;
use crate::models::Game;
use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn get_save_location(config: Option<&Config>) -> Option<PathBuf> {
    if let Ok(path) = std::env::var("CEMU_PATH") {
        let path = PathBuf::from(path);
        if path.join("mlc01/usr/save").exists() || path.join("mlc01").exists() {
            return Some(path);
        }
    }

    if let Some(cfg) = config {
        if let Some(ref path) = cfg.paths.cemu {
            if path.join("mlc01/usr/save").exists() || path.join("mlc01").exists() {
                return Some(path.clone());
            }
        }
    }

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::data_dir().map(|d| d.join("Cemu")),
        dirs::home_dir().map(|h| h.join(".local/share/Cemu")),
        dirs::home_dir().map(|h| h.join(".var/app/info.cemu.Cemu/data/Cemu")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::data_dir().map(|d| d.join("Cemu")),
            dirs::config_dir().map(|d| d.join("Cemu")),
            dirs::home_dir().map(|h| h.join("Cemu")),
            Some(PathBuf::from("C:/Program Files/Cemu")),
            Some(PathBuf::from("C:/Program Files (x86)/Cemu")),
        ];
        for drive in 'D'..='Z' {
            c.push(Some(PathBuf::from(format!("{}:\\Cemu", drive))));
            c.push(Some(PathBuf::from(format!("{}:\\Games\\Cemu", drive))));
            c.push(Some(PathBuf::from(format!("{}:\\Emulators\\Cemu", drive))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Cemu"))];

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let candidates: [Option<PathBuf>; 0] = [];

    candidates
        .into_iter()
        .flatten()
        .find(|p| p.join("mlc01/usr/save").exists() || p.join("mlc01").exists())
}

pub fn list_cemu(config: Option<&Config>) -> Result<()> {
    let games = find_cemu_games(config)?;
    if games.is_empty() {
        println!("No Cemu saves found...");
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

pub fn find_cemu_games(config: Option<&Config>) -> Result<Vec<Game>> {
    let base = get_save_location(config).context(
        "Cemu save directory not found. Try setting CEMU_PATH or adding to config file...",
    )?;
    let mut games = vec![];

    let saves = base.join("mlc01/usr/save");
    if saves.exists() {
        for account in std::fs::read_dir(&saves)? {
            let account = account?;
            if !account.file_type()?.is_dir() {
                continue;
            }

            let account_path = account.path();
            for entry in std::fs::read_dir(&account_path)? {
                let entry = entry?;
                if !entry.file_type()?.is_dir() {
                    continue;
                }

                let title_id = entry.file_name().to_string_lossy().to_string();
                if title_id.len() == 16 && title_id.chars().all(|c| c.is_ascii_hexdigit()) {
                    games.push(Game {
                        name: format!("WiiU_{}", title_id),
                        save_path: entry.path(),
                    });
                }
            }
        }
    }

    let shader_cache = base.join("shaderCache");
    if shader_cache.exists() {
        games.push(Game {
            name: "ShaderCache".to_string(),
            save_path: shader_cache,
        });
    }

    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(games)
}
