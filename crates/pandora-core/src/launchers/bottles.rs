//! Bottles (Linux): Wine bottles, and the saves inside them.
//!
//! A bottle is a Wine prefix with a program in it. The prefix holds the
//! program itself, which can be tens of gigabytes and is not saves at all,
//! so Pandora looks for the places a Wine game keeps its saves instead of
//! offering the whole bottle as one game.
//!
//! The places it looks are the ones the games themselves use:
//!
//! - `AppData/LocalLow`, where Unity and Unreal games keep their data,
//! - `AppData/Roaming`, where many games keep their settings,
//! - `Documents/My Games` and `Saved Games`, where the older ones keep their
//!   saves.
//!
//! A bottle is usually named after the game in it, and a folder with that
//! name inside one of those places is its saves.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Bottles;

impl Emulator for Bottles {
    const NAME: &'static str = "Bottles";
    const ENV_VAR: &'static str = "BOTTLES_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.bottles.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        // Bottles is Linux-only.
        #[cfg(target_os = "linux")]
        let candidates = [
            // The bottles live in the data folder.
            dirs::data_dir().map(|d| d.join("bottles")),
            dirs::home_dir().map(|h| h.join(".var/app/com.bottles.Bottles/data/bottles")),
            // Older versions kept them in the settings folder.
            dirs::config_dir().map(|d| d.join("bottles")),
        ];

        #[cfg(not(target_os = "linux"))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("bottles").is_dir() || path.join("versions").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        for bottle in find_bottles(base) {
            let Some(name) = bottle.file_name().map(|n| n.to_string_lossy().to_string()) else {
                continue;
            };

            // The saves inside the bottle, each one a game of its own.
            for save in crate::launchers::lutris::find_saves(&bottle, &name) {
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

/// The bottles under a Bottles folder.
///
/// Newer versions keep them under the version they were made with, and older
/// ones kept them straight away, so both are looked for.
fn find_bottles(base: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();

    // The newer layout: versions/<version>/bottles/<bottle>.
    if let Ok(versions) = fs::read_dir(base.join("versions")) {
        for version in versions.filter_map(std::result::Result::ok) {
            collect_bottles(&version.path().join("bottles"), &mut found);
        }
    }

    // The older layout: bottles/<bottle>.
    collect_bottles(&base.join("bottles"), &mut found);

    found.sort();
    found.dedup();
    found
}

/// The bottles in a folder.
fn collect_bottles(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.filter_map(std::result::Result::ok) {
        let path = entry.path();

        // A bottle has a prefix in it. A portable bottle keeps the same
        // shape, so it is found the same way.
        if path.is_dir() && path.join("drive_c").is_dir() {
            found.push(path);
        }
    }
}
