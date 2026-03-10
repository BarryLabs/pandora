use crate::models::Game;
use anyhow::Result;
use std::path::PathBuf;

pub fn get_save_location() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("CITRON_PATH") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }

    #[cfg(target_os = "linux")]
    {
        let home = dirs::home_dir()?;
        let candidates = [
            home.join(".local/share/Citron"),
            home.join(".var/app/com.gitlab.citron.Citron/data/Citron"),
            home.join(".config/Citron"),
        ];
        candidates.into_iter().find(|p| p.exists())
    }

    #[cfg(target_os = "windows")]
    {
        let appdata = dirs::data_dir()?;
        let path = appdata.join("Citron");
        if path.exists() {
            return Some(path);
        }
        None
    }

    #[cfg(target_os = "macos")]
    {
        let home = dirs::home_dir()?;
        let path = home.join("Library/Application Support/Citron");
        if path.exists() {
            return Some(path);
        }
        None
    }
}

pub fn list_citron() -> Result<()> {
    if let Some(path) = get_save_location() {
        println!("Citron save location: {}", path.display());
        let games = find_citron_games()?;
        if games.is_empty() {
            println!("No games with saves found.");
        } else {
            println!("Found {} games:", games.len());
            for game in games {
                println!("  {} -> {}", game.name, game.save_path.display());
            }
        }
    } else {
        println!("Citron save location not found.");
    }
    Ok(())
}

pub fn find_citron_games() -> Result<Vec<Game>> {
    let base = match get_save_location() {
        Some(path) => path,
        None => return Ok(vec![]),
    };

    let save_root = base.join("nand/user/save");
    if !save_root.exists() {
        let alt_save = base.join("save");
        if alt_save.exists() {
            return scan_save_directory(&alt_save);
        }
        return Ok(vec![]);
    }

    scan_save_directory(&save_root)
}

fn scan_save_directory(save_root: &PathBuf) -> Result<Vec<Game>> {
    let mut games = Vec::new();

    for entry in std::fs::read_dir(save_root)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let name = entry.file_name().to_string_lossy().to_string();

        if name.starts_with("00000000") || name == "System" || name == "common" {
            continue;
        }

        let game_name = if name.len() == 16 && name.chars().all(|c| c.is_ascii_hexdigit()) {
            format!("Game [{}]", &name[..8])
        } else {
            name
        };

        games.push(Game {
            name: game_name,
            save_path: path,
        });
    }

    Ok(games)
}
