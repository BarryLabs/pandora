//! Lutris (Linux): Wine games, and the saves inside their prefixes.
//!
//! A Lutris game is a Wine prefix with the game in it. The prefix holds the
//! game files, which can be tens of gigabytes and are not saves at all, so
//! Pandora looks for the places a Wine game keeps its saves instead of
//! offering the whole prefix as one game.
//!
//! The places it looks are the ones the games themselves use:
//!
//! - `AppData/LocalLow`, where Unity and Unreal games keep their data,
//! - `AppData/Roaming`, where many games keep their settings,
//! - `Documents` and `Saved Games`, where the older ones keep their saves.
//!
//! A folder named after the game inside one of those places is its saves.
//!
//! Games that come from a store, such as Steam, are left to the store's own
//! launcher, because that is where their saves are.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Lutris;

/// The parts of a Lutris game file that this module reads.
#[derive(Deserialize)]
struct GameFile {
    name: Option<String>,
    game: Option<GameSection>,
    /// The store the game comes from, such as `steam`.
    service: Option<String>,
}

#[derive(Deserialize)]
struct GameSection {
    prefix: Option<PathBuf>,
}

/// The places inside a Wine prefix where games keep their saves.
const SAVE_ROOTS: &[&str] = &[
    "AppData/LocalLow",
    "AppData/Roaming",
    "Documents/My Games",
    "Saved Games",
];

/// Folders that hold rubbish rather than saves.
const NOT_SAVES: &[&str] = &[
    "cache",
    "cachedata",
    "code cache",
    "crashpad",
    "gpucache",
    "logs",
    "temp",
    "tmp",
    "crashes",
    "shadercache",
    "webcache",
];

impl Emulator for Lutris {
    const NAME: &'static str = "Lutris";
    const ENV_VAR: &'static str = "LUTRIS_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.lutris.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        // Lutris is Linux-only.
        #[cfg(target_os = "linux")]
        let candidates = [
            // The game definitions live in the data folder.
            dirs::data_dir().map(|d| d.join("lutris")),
            dirs::config_dir().map(|d| d.join("lutris")),
            dirs::home_dir().map(|h| h.join(".var/app/net.lutris.Lutris/data/lutris")),
            dirs::home_dir().map(|h| h.join(".var/app/net.lutris.Lutris/config/lutris")),
            dirs::home_dir().map(|h| h.join(".local/share/lutris")),
        ];

        #[cfg(not(target_os = "linux"))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("games").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let games_dir = base.join("games");
        if !games_dir.is_dir() {
            return Ok(Vec::new());
        }

        let mut files: Vec<PathBuf> = fs::read_dir(&games_dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.is_file()
                    && matches!(p.extension().and_then(|e| e.to_str()), Some("yml" | "yaml"))
            })
            .collect();
        files.sort();

        let mut games = Vec::new();
        let mut seen_prefixes = HashSet::new();

        for file in files {
            let text = fs::read_to_string(&file).with_context(|| {
                format!("Failed to read Lutris game file: {}...", file.display())
            })?;
            let parsed: GameFile = serde_yaml_ng::from_str(&text).with_context(|| {
                format!("Failed to parse Lutris game file: {}...", file.display())
            })?;

            // A game from a store keeps its saves with that store, and the
            // store's own launcher already looks there.
            if parsed.service.is_some() {
                continue;
            }

            let Some(prefix) = parsed.game.and_then(|g| g.prefix) else {
                continue; // Native game, or no prefix recorded.
            };
            if !prefix.is_dir() || !seen_prefixes.insert(prefix.clone()) {
                continue;
            }

            let name = parsed.name.unwrap_or_else(|| {
                file.file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default()
            });

            // The saves inside the prefix, each one a game of its own.
            let saves = find_saves(&prefix, &name);
            if saves.is_empty() {
                continue;
            }

            for save in saves {
                let label = save
                    .file_name()
                    .map_or_else(|| name.clone(), |s| s.to_string_lossy().to_string());

                // The folder is often named after the game, and saying it
                // twice is just noise.
                let name = if label.eq_ignore_ascii_case(&name) {
                    name.clone()
                } else {
                    format!("{name} ({label})")
                };

                games.push(Game {
                    name,
                    save_path: save,
                    files: None,
                });
            }
        }

        Ok(games)
    }
}

/// The folders in a Wine prefix that hold the saves of a game.
///
/// Only folders named after the game are taken, so the game's own files and
/// the rubbish around them are left alone.
///
/// The prefix is the folder with `drive_c` in it, which is what Lutris and
/// Bottles both keep their prefixes in.
pub fn find_saves(prefix: &Path, game: &str) -> Vec<PathBuf> {
    let users = prefix.join("drive_c/users");
    let Ok(users) = fs::read_dir(&users) else {
        return Vec::new();
    };

    let mut found = Vec::new();

    for user in users.filter_map(std::result::Result::ok) {
        if !user.path().is_dir() {
            continue;
        }

        for root in SAVE_ROOTS {
            let root = user.path().join(root);
            let mut here = Vec::new();
            find_named(&root, game, 2, &mut here);

            for path in here {
                if !found.contains(&path) {
                    found.push(path);
                }
            }
        }
    }

    found
}

/// The folders under `dir` that are named after the game.
///
/// The search goes two levels down, because a game often keeps its saves in
/// a folder named after the company that made it.
fn find_named(dir: &Path, game: &str, depth: usize, found: &mut Vec<PathBuf>) {
    if depth == 0 {
        return;
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.filter_map(std::result::Result::ok) {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };

        if is_rubbish(&name) {
            continue;
        }

        if name_matches(&name, game) {
            found.push(path.clone());
            continue;
        }

        find_named(&path, game, depth - 1, found);
    }
}

/// True when a folder is named after the game.
fn name_matches(folder: &str, game: &str) -> bool {
    let folder = normalise(folder);
    let game = normalise(game);

    if folder.is_empty() || game.is_empty() {
        return false;
    }

    // Short names would match too much.
    if folder.len() < 4 || game.len() < 4 {
        return false;
    }

    folder == game || folder.contains(&game) || game.contains(&folder)
}

/// A name with the spaces and punctuation taken out.
fn normalise(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

/// True when a folder holds caches and logs rather than saves.
fn is_rubbish(name: &str) -> bool {
    let name = normalise(name);
    NOT_SAVES.iter().any(|rubbish| name.contains(rubbish))
}
