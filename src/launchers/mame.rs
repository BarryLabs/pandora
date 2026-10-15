//! MAME: NVRAM saves in the `nvram` folder of its data directory.
//!
//! MAME stores a machine's NVRAM under `nvram/<machine>/` when it is
//! device-based, or as a single `nvram/<machine>.nv` file. Each machine folder
//! or file is one entry.
//!
//! MAME's `nvram` path is relative to where it runs, or set in `mame.ini`
//! (`nvram_directory`, `plugindatapath`). Pandora checks `~/.mame`, which is a
//! common convention rather than a MAME default. For any other location, set
//! `paths.mame` or `MAME_PATH` to the folder that contains `nvram/`.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Mame;

impl Emulator for Mame {
    const NAME: &'static str = "MAME";
    const ENV_VAR: &'static str = "MAME_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.mame.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [dirs::home_dir().map(|h| h.join(".mame"))];

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join(".mame"))];

        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("nvram").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let nvram = base.join("nvram");
        if !nvram.is_dir() {
            return Ok(Vec::new());
        }

        let mut games = Vec::new();
        for entry in fs::read_dir(&nvram)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            // A machine folder or a single .nv file.
            let kind = entry.file_type()?;
            if kind.is_dir() || kind.is_file() {
                games.push(Game {
                    name,
                    save_path: entry.path(),
                    files: None,
                });
            }
        }
        Ok(games)
    }
}
