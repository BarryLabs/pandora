use crate::Game;
use crate::config::{Config, EmulatorPaths, SteamMode};
use crate::launchers::Emulator;
use anyhow::Result;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const MAX_DEPTH: usize = 4;
const SKIP_SYSTEM_DIRS: &[&str] = &["proc", "sys", "dev", "run", "boot", "efi", "tmp", "var/tmp"];

pub struct Steam;

impl Emulator for Steam {
    const NAME: &'static str = "Steam";
    const ENV_VAR: &'static str = "STEAM_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.steam.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        let mut candidates = Vec::new();

        #[cfg(target_os = "linux")]
        {
            if let Some(home) = dirs::home_dir() {
                candidates.extend([
                    home.join(".local/share/Steam"),
                    home.join(".steam/steam"),
                    home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
                    home.join("snap/steam/common/.local/share/Steam"),
                ]);
            }
        }

        #[cfg(target_os = "windows")]
        {
            candidates.extend([
                PathBuf::from("C:/Program Files (x86)/Steam"),
                PathBuf::from("C:/Program Files/Steam"),
            ]);
        }

        #[cfg(target_os = "macos")]
        {
            if let Some(home) = dirs::home_dir() {
                candidates.push(home.join("Library/Application Support/Steam"));
            }
        }

        candidates
    }

    fn validate(path: &Path) -> bool {
        path.join("steamapps").exists()
    }

    fn find_games(base: &Path) -> Result<Vec<Game>> {
        let config = Config::load().unwrap_or_default();
        if config.backup.steam_mode == SteamMode::Saves {
            find_steam_save_folders(base)
        } else {
            discover_all_libraries_from(base)
        }
    }
}

fn is_steam_library(path: &Path) -> bool {
    path.join("steamapps/common").is_dir()
}

fn normalize_library(path: PathBuf) -> Option<PathBuf> {
    if is_steam_library(&path) {
        Some(std::fs::canonicalize(&path).unwrap_or(path))
    } else if path.file_name() == Some("steamapps".as_ref()) {
        Some(path.parent().unwrap_or(&path).to_path_buf())
    } else {
        None
    }
}

fn discover_all_libraries_from(base: &Path) -> Result<Vec<Game>> {
    let mut libraries = Vec::new();
    let mut seen = HashSet::new();

    let mut add_library = |path: PathBuf| {
        if let Some(lib) = normalize_library(path)
            && seen.insert(lib.clone())
        {
            libraries.push(lib);
        }
    };

    add_library(base.to_path_buf());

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

                if let Some(name) = entry.file_name().to_str()
                    && SKIP_SYSTEM_DIRS.contains(&name)
                {
                    continue;
                }

                if entry.file_name() == "steamapps"
                    && entry.file_type().is_dir()
                    && let Some(parent) = entry.path().parent()
                {
                    add_library(parent.to_path_buf());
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

    find_common_directories(&libraries)
}

fn find_common_directories(libraries: &[PathBuf]) -> Result<Vec<Game>> {
    let common_dirs: Vec<PathBuf> = libraries
        .iter()
        .map(|lib| lib.join("steamapps/common"))
        .filter(|p| p.is_dir())
        .collect();

    if common_dirs.is_empty() {
        anyhow::bail!("No Steam 'common' directories found. Try setting STEAM_PATH...");
    }

    let mut games = Vec::new();
    let mut seen_names = HashSet::new();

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

            if name.starts_with('.') {
                continue;
            }

            let is_non_game = [
                "Proton",
                "SteamLinuxRuntime",
                "Steamworks Shared",
                "Steamworks",
                "Steam Controller",
                "SteamVR",
                "tools",
                "sdk",
                "redistributables",
            ]
            .iter()
            .any(|&prefix| name.starts_with(prefix));

            if is_non_game {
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

    Ok(games)
}

fn find_steam_save_folders(base: &Path) -> Result<Vec<Game>> {
    let mut games = Vec::new();
    let mut seen = HashSet::new();

    let userdata = base.join("userdata");
    if userdata.exists() {
        for user_entry in std::fs::read_dir(&userdata)? {
            let user_entry = user_entry?;
            if !user_entry.file_type()?.is_dir() {
                continue;
            }

            let user_path = user_entry.path();
            for app_entry in std::fs::read_dir(&user_path)? {
                let app_entry = app_entry?;
                if !app_entry.file_type()?.is_dir() {
                    continue;
                }

                let app_id = app_entry.file_name().to_string_lossy().to_string();
                let app_path = app_entry.path();
                let name = format!("Steam_{}", app_id);
                if seen.insert(name.clone()) {
                    games.push(Game {
                        name,
                        save_path: app_path,
                    });
                }
            }
        }
    }

    let compatdata = base.join("steamapps/compatdata");
    if compatdata.exists() {
        for entry in std::fs::read_dir(&compatdata)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }

            let app_id = entry.file_name().to_string_lossy().to_string();
            let prefix = entry.path();
            let prefix_saves = prefix.join("pfx/drive_c/users");

            if prefix_saves.exists() {
                for walk_entry in WalkDir::new(&prefix_saves).max_depth(6) {
                    let walk_entry = match walk_entry {
                        Ok(e) => e,
                        Err(_) => continue,
                    };

                    if walk_entry.file_name() == "My Documents" && walk_entry.file_type().is_dir() {
                        let name = format!("Proton_{}", app_id);
                        if seen.insert(name.clone()) {
                            games.push(Game {
                                name,
                                save_path: walk_entry.path().to_path_buf(),
                            });
                        }
                    }
                }
            }

            let name = format!("ProtonPrefix_{}", app_id);
            if seen.insert(name.clone()) {
                games.push(Game {
                    name,
                    save_path: entry.path(),
                });
            }
        }
    }

    games.sort_by_key(|g| g.name.to_lowercase());
    Ok(games)
}

/// Public entry point used by `list_steam`.
pub fn list_steam(config: Option<&crate::config::Config>) -> Result<()> {
    use crate::launchers;
    let games = launchers::find_games::<Steam>(config)?;

    if games.is_empty() {
        println!("No Steam data found...");
        let scanned: Vec<PathBuf> =
            if let Some(base) = launchers::get_save_location::<Steam>(config) {
                if config
                    .map(|c| c.backup.steam_mode == SteamMode::Saves)
                    .unwrap_or(false)
                {
                    vec![base.join("userdata"), base.join("steamapps/compatdata")]
                        .into_iter()
                        .filter(|p| p.is_dir())
                        .collect()
                } else {
                    let libs: Vec<PathBuf> = discover_all_libraries_from(&base)
                        .map(|g| g.into_iter().map(|game| game.save_path).collect())
                        .unwrap_or_default();
                    libs.into_iter()
                        .map(|p| p.join("steamapps/common"))
                        .filter(|p| p.is_dir())
                        .collect()
                }
            } else {
                Vec::new()
            };

        if scanned.is_empty() {
            println!("No Steam libraries discovered. Try setting STEAM_PATH...");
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
