use crate::Game;
use crate::cli::Launcher;
use crate::config::{Config, EmulatorPaths, SteamMode};
use crate::launchers::Emulator;
use crate::titledb::{self, TitleDb};
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[cfg(any(target_os = "linux", target_os = "macos"))]
const MAX_DEPTH: usize = 4;
#[cfg(target_os = "linux")]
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

        // UNTESTED: written without access to a Mac. Verify before relying on it.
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
            find_steam_save_folders(base, config.and_then(|c| c.title_db.as_ref()))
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

    if let Some(library) = crate::config::env_path(&["STEAM_LIBRARY_PATH", "STEAM_LIBRARY"]) {
        add_library(library);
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

    // UNTESTED: written without access to a Mac. Verify before relying on it.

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
                    files: None,
                });
            }
        }
    }

    Ok(games)
}

/// One save-related location for a Steam app, before its final name is chosen.
struct SaveEntry {
    label: String,
    app_id: String,
    path: PathBuf,
}

/// Save-related entries for each Steam app, labelled with the game's name.
///
/// Labels come from the installed game's `appmanifest_<id>.acf`, then from the
/// title database (key `steam:<id>`), and finally fall back to `App <id>`. When
/// two apps end up with the same label, the app ID is added to those labels.
pub fn find_steam_save_folders(base: &Path, titles: Option<&TitleDb>) -> Result<Vec<Game>> {
    let names = installed_app_names(base);
    let mut entries: Vec<SaveEntry> = Vec::new();
    let mut seen: HashSet<(&'static str, String)> = HashSet::new();

    let mut add = |kind: &'static str, suffix: &str, app_id: &str, path: PathBuf| {
        if seen.insert((kind, app_id.to_string())) {
            entries.push(SaveEntry {
                label: format!("{} ({})", game_label(app_id, &names, titles), suffix),
                app_id: app_id.to_string(),
                path,
            });
        }
    };

    let userdata = base.join("userdata");
    if userdata.exists() {
        for user_entry in std::fs::read_dir(&userdata)? {
            let user_entry = user_entry?;
            if !user_entry.file_type()?.is_dir() {
                continue;
            }

            for app_entry in std::fs::read_dir(user_entry.path())? {
                let app_entry = app_entry?;
                if !app_entry.file_type()?.is_dir() {
                    continue;
                }
                let app_id = app_entry.file_name().to_string_lossy().to_string();
                add("steam", "Steam data", &app_id, app_entry.path());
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
            let prefix_saves = entry.path().join("pfx/drive_c/users");

            if prefix_saves.exists() {
                for walk_entry in WalkDir::new(&prefix_saves).max_depth(6) {
                    let Ok(walk_entry) = walk_entry else { continue };
                    if walk_entry.file_name() == "My Documents" && walk_entry.file_type().is_dir() {
                        add(
                            "proton",
                            "Proton documents",
                            &app_id,
                            walk_entry.path().to_path_buf(),
                        );
                    }
                }
            }

            add("prefix", "Wine prefix", &app_id, entry.path());
        }
    }

    // Two apps can share a label. Add the app ID to every label used more than once.
    let mut counts: HashMap<String, usize> = HashMap::new();
    for entry in &entries {
        *counts.entry(entry.label.clone()).or_insert(0) += 1;
    }

    let mut games: Vec<Game> = entries
        .into_iter()
        .map(|entry| {
            let name = if counts.get(&entry.label).copied().unwrap_or(0) > 1 {
                format!("{} [{}]", entry.label, entry.app_id)
            } else {
                entry.label
            };
            Game {
                name,
                save_path: entry.path,
                files: None,
            }
        })
        .collect();

    games.sort_by_key(|g| g.name.to_lowercase());
    Ok(games)
}

/// Map each installed app ID to its name, read from `steamapps/appmanifest_<id>.acf`.
///
/// Games can be installed in any Steam library, so every library listed in
/// `libraryfolders.vdf` is searched, along with the Steam root itself. If an app
/// appears in more than one library, the first name found is kept.
fn installed_app_names(base: &Path) -> HashMap<String, String> {
    let mut names = HashMap::new();

    let mut roots = vec![base.to_path_buf()];
    roots.extend(library_folders_from_vdf(base));
    if let Some(library) = crate::config::env_path(&["STEAM_LIBRARY_PATH", "STEAM_LIBRARY"]) {
        roots.push(library);
    }

    for root in roots {
        let Ok(entries) = std::fs::read_dir(root.join("steamapps")) else {
            continue;
        };
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().to_string();
            let Some(app_id) = file
                .strip_prefix("appmanifest_")
                .and_then(|s| s.strip_suffix(".acf"))
            else {
                continue;
            };
            let Ok(text) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            if let Some(name) = acf_value(&text, "name") {
                names.entry(app_id.to_string()).or_insert(name);
            }
        }
    }
    names
}

/// Read one value from Valve's KeyValues text format, where a line looks like
/// `"key"<whitespace>"value"`.
fn acf_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let parts: Vec<&str> = line.split('"').collect();
        (parts.len() >= 4 && parts[1] == key).then(|| parts[3].to_string())
    })
}

/// The best human-readable name for a Steam app.
fn game_label(app_id: &str, names: &HashMap<String, String>, titles: Option<&TitleDb>) -> String {
    if let Some(name) = names.get(app_id) {
        return name.clone();
    }
    let resolved = titledb::resolve_name(titles, Launcher::Steam, app_id);
    if resolved != app_id {
        return resolved;
    }
    format!("App {}", app_id)
}
