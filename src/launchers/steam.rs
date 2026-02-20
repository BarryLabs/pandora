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

    #[cfg(target_os = "linux")]
    let candidates = [
        dirs::home_dir().map(|h| h.join(".local/share/Steam")),
        dirs::home_dir().map(|h| h.join(".steam/steam")),
        dirs::home_dir().map(|h| h.join(".steam/debian-installation")),
        dirs::home_dir().map(|h| h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam")),
        dirs::home_dir().map(|h| h.join("snap/steam/common/.local/share/Steam")),
    ];

    #[cfg(target_os = "windows")]
    let candidates = {
        let mut c = vec![
            dirs::data_dir().map(|d| d.join("../Program Files (x86)/Steam")),
            Some(PathBuf::from("C:/Program Files (x86)/Steam")),
            Some(PathBuf::from("C:/Program Files/Steam")),
        ];
        for drive in ['D', 'E', 'F', 'G'] {
            c.push(Some(PathBuf::from(format!("{}:/Steam", drive))));
            c.push(Some(PathBuf::from(format!(
                "{}:/Program Files (x86)/Steam",
                drive
            ))));
        }
        c
    };

    #[cfg(target_os = "macos")]
    let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Steam"))];

    for candidate in candidates.iter().flatten() {
        if candidate.join("userdata").exists() || candidate.join("steamapps").exists() {
            return Some(candidate.to_path_buf());
        }
    }
    None
}

fn get_library_folders(steam_path: &Path) -> Vec<PathBuf> {
    let mut libraries = vec![steam_path.join("steamapps")];

    let vdf_path = steam_path.join("steamapps/libraryfolders.vdf");
    let content = match std::fs::read_to_string(&vdf_path) {
        Ok(c) => c,
        Err(_) => return libraries,
    };

    let mut in_path_block = false;
    let mut brace_depth = 0;
    let mut current_path = String::new();

    for line in content.lines() {
        let line = line.trim();

        if line.contains('{') {
            brace_depth += 1;
            continue;
        }
        if line.contains('}') {
            brace_depth -= 1;
            if in_path_block && brace_depth == 1 {
                in_path_block = false;
                let clean = current_path.trim().trim_matches('"').to_string();
                if !clean.is_empty() {
                    libraries.push(PathBuf::from(clean).join("steamapps"));
                }
                current_path.clear();
            }
            continue;
        }

        if line.starts_with("\"path\"") || line.starts_with("\"Path\"") {
            in_path_block = true;
            if let Some(quote_start) = line[6..].find('"') {
                let after_key = &line[6 + quote_start..];
                if let (Some(start), Some(end)) = (after_key.find('"'), after_key.rfind('"')) {
                    if start != end {
                        let path = &after_key[start + 1..end];
                        libraries.push(PathBuf::from(path).join("steamapps"));
                        in_path_block = false;
                    }
                }
            }
        } else if in_path_block && brace_depth == 2 {
            if line.starts_with('"') && line.ends_with('"') {
                let path = line.trim_matches('"');
                libraries.push(PathBuf::from(path).join("steamapps"));
                in_path_block = false;
            }
        }
    }

    libraries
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

    let name_cache = build_name_cache(&steam_path);

    let mut games = vec![];

    for user_entry in std::fs::read_dir(&userdata)? {
        let user_entry = user_entry?;
        if !user_entry.file_type()?.is_dir() {
            continue;
        }

        let file_name = user_entry.file_name();
        let folder_name = file_name.to_string_lossy();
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

            let name = name_cache
                .get(&app_id)
                .cloned()
                .unwrap_or_else(|| format!("app_{}", app_id));

            games.push(Game { name, save_path });
        }
    }

    Ok(games)
}

fn build_name_cache(steam_path: &Path) -> HashMap<String, String> {
    let mut cache = HashMap::new();
    let libraries = get_library_folders(steam_path);

    for library in libraries {
        if !library.exists() {
            continue;
        }

        if let Ok(entries) = std::fs::read_dir(&library) {
            for entry in entries.filter_map(|e| e.ok()) {
                let name = entry.file_name();
                let name_str = name.to_string_lossy();

                if name_str.starts_with("appmanifest_") && name_str.ends_with(".acf") {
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
        }
    }

    cache
}

fn parse_acf_name(path: &Path) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;

    for line in content.lines() {
        let line = line.trim();
        if line.starts_with("\"name\"") {
            let parts: Vec<&str> = line.splitn(4, '"').collect();
            if parts.len() >= 4 {
                return Some(parts[3].to_string());
            }
        }
    }
    None
}
