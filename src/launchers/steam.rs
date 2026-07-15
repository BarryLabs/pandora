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

    fn find_games(base: &Path, config: Option<&Config>) -> Result<Vec<Game>> {
        let steam_mode = config.map(|c| c.backup.steam_mode).unwrap_or_default();
        if steam_mode == SteamMode::Saves {
            find_steam_save_folders(base)
        } else {
            discover_all_libraries_from(base)
        }
    }
}

pub fn is_steam_library(path: &Path) -> bool {
    path.join("steamapps/common").is_dir()
}

pub fn normalize_library(path: PathBuf) -> Option<PathBuf> {
    if is_steam_library(&path) {
        Some(std::fs::canonicalize(&path).unwrap_or(path))
    } else if path.file_name() == Some("steamapps".as_ref()) {
        Some(path.parent().unwrap_or(&path).to_path_buf())
    } else {
        None
    }
}

/// Read additional Steam library folders from `steamapps/libraryfolders.vdf`.
/// This is the canonical registry on modern Steam installs and avoids costly
/// deep filesystem scans.
fn library_folders_from_vdf(base: &Path) -> Vec<PathBuf> {
    let path = base.join("steamapps/libraryfolders.vdf");
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };

    let mut folders = Vec::new();
    for line in content.lines() {
        let mut tokens = line.split('"').map(str::trim).filter(|s| !s.is_empty());
        if let Some(key) = tokens.next()
            && key.eq_ignore_ascii_case("path")
            && let Some(value) = tokens.next()
        {
            folders.push(PathBuf::from(value.replace("\\\\", "\\")));
        }
    }
    folders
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

    for lib in library_folders_from_vdf(base) {
        add_library(lib);
    }

    #[cfg(target_os = "linux")]
    {
        let search_roots = [
            Path::new("/mnt"),
            Path::new("/media"),
            Path::new("/run/media"),
            Path::new("/opt"),
            Path::new("/persist"),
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

pub fn find_common_directories(libraries: &[PathBuf]) -> Result<Vec<Game>> {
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

pub fn find_steam_save_folders(base: &Path) -> Result<Vec<Game>> {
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
