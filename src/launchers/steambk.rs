use crate::models::Game;
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub fn get_save_location() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("STEAM_PATH") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }

    let candidates: Vec<PathBuf> = {
        #[cfg(target_os = "linux")]
        {
            let home = dirs::home_dir()?;
            vec![
                home.join(".local/share/Steam"),
                home.join(".steam/steam"),
                home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
                home.join("snap/steam/common/.local/share/Steam"),
            ]
        }
        #[cfg(target_os = "windows")]
        {
            let mut c = vec![
                PathBuf::from("C:/Program Files (x86)/Steam"),
                PathBuf::from("C:/Program Files/Steam"),
            ];
            for drive in 'D'..='G' {
                c.push(PathBuf::from(format!("{}:/Steam", drive)));
                c.push(PathBuf::from(format!(
                    "{}:/Program Files (x86)/Steam",
                    drive
                )));
            }
            c
        }
        #[cfg(target_os = "macos")]
        {
            dirs::home_dir().map(|h| vec![h.join("Library/Application Support/Steam")])?
        }
    };

    candidates
        .into_iter()
        .find(|p| p.join("userdata").exists() || p.join("steamapps").exists())
}

fn get_library_folders(steam_path: &Path) -> Vec<PathBuf> {
    let mut libraries = vec![steam_path.join("steamapps")];

    let vdf_path = steam_path.join("steamapps/libraryfolders.vdf");
    let content = match std::fs::read_to_string(&vdf_path) {
        Ok(c) => c,
        Err(_) => return libraries,
    };

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('{') || line.starts_with('}') {
            continue;
        }

        if let Some((key, value)) = parse_vdf_kv(line) {
            let is_path_key = key.eq_ignore_ascii_case("path");
            let is_index = key.parse::<u32>().is_ok();

            if (is_path_key || is_index) && looks_like_path(&value) {
                let lib_path = PathBuf::from(&value).join("steamapps");
                if lib_path.exists() && !libraries.contains(&lib_path) {
                    libraries.push(lib_path);
                }
            }
        }
    }

    libraries
}

fn parse_vdf_kv(line: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = line.split('"').collect();

    if parts.len() >= 5 {
        let key = parts[1].trim();
        let value = parts[3].trim();

        if !key.is_empty() {
            return Some((key.to_string(), value.to_string()));
        }
    }
    None
}

fn looks_like_path(s: &str) -> bool {
    s.contains(['/', '\\', ':'])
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

    if !userdata.exists() {
        anyhow::bail!("Steam userdata directory not found");
    }

    let name_cache = build_name_cache(&steam_path);
    let mut games = Vec::new();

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
            let app_path = app_entry.path();

            let save_path = ["remote", "local"]
                .iter()
                .map(|sub| app_path.join(sub))
                .find(|p| p.exists());

            if let Some(save_path) = save_path {
                let name = name_cache
                    .get(&app_id)
                    .cloned()
                    .unwrap_or_else(|| format!("app_{}", app_id));
                games.push(Game { name, save_path });
            }
        }
    }

    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(games)
}

fn build_name_cache(steam_path: &Path) -> HashMap<String, String> {
    let libraries = get_library_folders(steam_path);
    let mut cache = HashMap::new();

    for library in libraries {
        let Ok(entries) = std::fs::read_dir(&library) else {
            continue;
        };

        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();

            if let Some(id) = name_str
                .strip_prefix("appmanifest_")
                .and_then(|s| s.strip_suffix(".acf"))
            {
                if let Some(game_name) = parse_acf_name(&entry.path()) {
                    cache.insert(id.to_string(), game_name);
                }
            }
        }
    }

    cache
}

fn parse_acf_name(path: &Path) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;

    for line in content.lines() {
        let line = line.trim();
        if line.starts_with("\"name\"") || line.starts_with("'name'") {
            if let Some((_, value)) = parse_vdf_kv(line) {
                if !value.is_empty() {
                    return Some(value);
                }
            }
        }
    }
    None
}
