use crate::models::Game;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub fn get_save_location() -> Option<PathBuf> {
    let candidates = [
        dirs::home_dir().map(|h| h.join(".local/share/Steam")),
        dirs::home_dir().map(|h| h.join(".steam/steam")),
        dirs::home_dir().map(|h| h.join(".steam/debian-installation")),
        dirs::data_dir().map(|d| d.join("..").join("Program Files (x86)/Steam")),
        Some(PathBuf::from("C:/Program Files (x86)/Steam")),
        dirs::home_dir().map(|h| h.join("Library/Application Support/Steam")),
    ];

    for candidate in candidates.iter().flatten() {
        if candidate.join("userdata").exists() {
            return Some(candidate.to_path_buf());
        }
    }
    None
}

pub fn list_steam() -> Result<()> {
    for game in find_steam_games()? {
        println!("{} ({})", game.name, game.save_path.display());
    }
    Ok(())
}

pub fn find_steam_games() -> Result<Vec<Game>> {
    let steam_path = get_save_location().context("Steam installation not found")?;
    let userdata = steam_path.join("userdata");

    let mut games = vec![];

    for user_entry in std::fs::read_dir(&userdata)? {
        let user_entry = user_entry?;
        if !user_entry.file_type()?.is_dir() {
            continue;
        }

        let folder_name = user_entry.file_name().to_string_lossy().to_string();
        if !folder_name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }

        for app_entry in std::fs::read_dir(user_entry.path())? {
            let app_entry = app_entry?;
            if !app_entry.file_type()?.is_dir() {
                continue;
            }

            let app_id = app_entry.file_name().to_string_lossy().to_string();

            let remote = app_entry.path().join("remote");
            let local = app_entry.path().join("local");

            let save_path = if remote.exists() {
                remote
            } else if local.exists() {
                local
            } else {
                continue;
            };

            let name = resolve_game_name(&steam_path, &app_id)
                .unwrap_or_else(|| format!("app_{}", app_id));

            games.push(Game { name, save_path });
        }
    }

    Ok(games)
}

fn resolve_game_name(steam_path: &Path, app_id: &str) -> Option<String> {
    let manifest = steam_path
        .join("steamapps")
        .join(format!("appmanifest_{}.acf", app_id));

    if !manifest.exists() {
        return None;
    }

    let content = std::fs::read_to_string(manifest).ok()?;

    for line in content.lines() {
        let line = line.trim();
        if line.starts_with("\"name\"") {
            let parts: Vec<&str> = line.split('"').collect();
            if parts.len() >= 4 {
                return Some(parts[3].to_string());
            }
        }
    }
    None
}
