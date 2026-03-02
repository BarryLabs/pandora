use crate::models::Game;
use anyhow::Result;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const MAX_DEPTH: usize = 4;
const SKIP_SYSTEM_DIRS: &[&str] = &["proc", "sys", "dev", "run", "boot", "efi", "tmp", "var/tmp"];

pub fn get_save_location() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("STEAM_PATH") {
        let path = PathBuf::from(path);
        if path.join("steamapps/common").is_dir() {
            return Some(path);
        }
        if path.join("common").is_dir() && path.file_name() == Some("steamapps".as_ref()) {
            return Some(path.parent().unwrap_or(&path).to_path_buf());
        }
    }

    #[cfg(target_os = "linux")]
    {
        let home = dirs::home_dir()?;
        let candidates = [
            home.join(".local/share/Steam"),
            home.join(".steam/steam"),
            home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
            home.join("snap/steam/common/.local/share/Steam"),
        ];
        candidates
            .into_iter()
            .find(|p| p.join("steamapps").exists())
    }

    #[cfg(target_os = "windows")]
    {
        let candidates = [
            PathBuf::from("C:/Program Files (x86)/Steam"),
            PathBuf::from("C:/Program Files/Steam"),
        ];
        if let Some(found) = candidates.iter().find(|p| p.join("steamapps").exists()) {
            return Some(found.clone());
        }
        None
    }

    #[cfg(target_os = "macos")]
    {
        let home = dirs::home_dir()?;
        let path = home.join("Library/Application Support/Steam");
        if path.join("steamapps").exists() {
            return Some(path);
        }
        None
    }
}

fn is_steam_library(path: &Path) -> bool {
    path.join("steamapps/common").is_dir()
}

fn discover_all_libraries() -> Vec<PathBuf> {
    let mut libraries = Vec::new();
    let mut seen = HashSet::new();

    let mut add_library = |path: PathBuf| {
        if is_steam_library(&path) {
            let canon = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if seen.insert(canon.clone()) {
                libraries.push(canon);
            }
        }
    };

    if let Some(main) = get_save_location() {
        add_library(main);
    }

    if let Ok(path_str) = std::env::var("STEAM_LIBRARY") {
        add_library(PathBuf::from(path_str));
    }

    #[cfg(target_os = "linux")]
    {
        let home = dirs::home_dir().unwrap_or_default();

        let search_roots = [
            home.as_path(),
            Path::new("/mnt"),
            Path::new("/media"),
            Path::new("/opt"),
            Path::new("/var"),
            Path::new("/persist"),
            Path::new("/home"),
        ];

        for root in search_roots {
            if !root.exists() {
                continue;
            }

            let walker = WalkDir::new(root)
                .max_depth(MAX_DEPTH)
                .follow_links(false)
                .same_file_system(false);

            for entry in walker {
                let entry = match entry {
                    Ok(e) => e,
                    Err(_) => continue,
                };

                if let Some(name) = entry.file_name().to_str() {
                    if SKIP_SYSTEM_DIRS.contains(&name) {
                        continue;
                    }
                }

                if entry.file_name() == "steamapps" && entry.file_type().is_dir() {
                    if let Some(parent) = entry.path().parent() {
                        add_library(parent.to_path_buf());
                    }
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        for drive in 'A'..='Z' {
            let drive_root = PathBuf::from(format!("{}:\\", drive));
            if !drive_root.exists() {
                continue;
            }

            let patterns = [
                format!("{}:\\Steam", drive),
                format!("{}:\\SteamLibrary", drive),
                format!("{}:\\Games\\Steam", drive),
                format!("{}:\\Games\\SteamLibrary", drive),
            ];
            for p in patterns.iter().map(PathBuf::from) {
                add_library(p);
            }

            let walker = WalkDir::new(&drive_root).max_depth(3).follow_links(false);

            for entry in walker {
                let entry = match entry {
                    Ok(e) => e,
                    Err(_) => continue,
                };

                if entry.file_name() == "steamapps" && entry.file_type().is_dir() {
                    if let Some(parent) = entry.path().parent() {
                        add_library(parent.to_path_buf());
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let home = dirs::home_dir().unwrap_or_default();

        for root in [home.as_path(), Path::new("/Volumes")] {
            if !root.exists() {
                continue;
            }

            let walker = WalkDir::new(root).max_depth(MAX_DEPTH).follow_links(false);

            for entry in walker {
                let entry = match entry {
                    Ok(e) => e,
                    Err(_) => continue,
                };

                if entry.file_name() == "steamapps" && entry.file_type().is_dir() {
                    if let Some(parent) = entry.path().parent() {
                        add_library(parent.to_path_buf());
                    }
                }
            }
        }
    }

    libraries
}

fn find_common_directories() -> Vec<PathBuf> {
    discover_all_libraries()
        .into_iter()
        .map(|lib| lib.join("steamapps/common"))
        .filter(|p| p.is_dir())
        .collect()
}

pub fn list_steam() -> Result<()> {
    let games = find_steam_games()?;

    if games.is_empty() {
        println!("No games found in Steam common folders");
        let scanned = find_common_directories();
        if scanned.is_empty() {
            println!(
                "No Steam libraries discovered. Try setting STEAM_PATH or STEAM_LIBRARY environment variable"
            );
        } else {
            println!("Scanned directories:");
            for dir in scanned {
                println!("  - {}", dir.display());
            }
        }
    } else {
        println!("Found {} games:", games.len());
        for game in games {
            println!("  {} -> {}", game.name, game.save_path.display());
        }
    }
    Ok(())
}

pub fn find_steam_games() -> Result<Vec<Game>> {
    let common_dirs = find_common_directories();

    if common_dirs.is_empty() {
        anyhow::bail!(
            "No Steam 'common' directories found. Set STEAM_PATH to your Steam installation or STEAM_LIBRARY to a specific library folder"
        );
    }

    let mut games = Vec::new();
    let mut seen_names: HashSet<String> = HashSet::new();

    const SKIP_ENTRIES: &[&str] = &[
        "Steamworks Shared",
        "Proton - Experimental",
        "Proton 3.7",
        "Proton 4.11",
        "Proton 5.0",
        "Proton 6.3",
        "Proton 7.0",
        "Proton 8.0",
        "Proton 9.0",
        "SteamLinuxRuntime",
        "SteamLinuxRuntime_soldier",
        "SteamLinuxRuntime_sniper",
        "SteamLinuxRuntime_scout",
    ];

    for common in common_dirs {
        let entries = match std::fs::read_dir(&common) {
            Ok(e) => e,
            Err(e) => {
                eprintln!("Warning: Cannot read {}: {}", common.display(), e);
                continue;
            }
        };

        for entry in entries.filter_map(|e| e.ok()) {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if !file_type.is_dir() {
                continue;
            }

            let name = entry.file_name().to_string_lossy().into_owned();

            if name.starts_with('.') || SKIP_ENTRIES.contains(&name.as_str()) {
                continue;
            }

            let name_lower = name.to_lowercase();
            if seen_names.insert(name_lower) {
                games.push(Game {
                    name,
                    save_path: entry.path(),
                });
            }
        }
    }

    games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    Ok(games)
}
