//! Mednafen: battery saves and memory cards in the `sav` folder of its base
//! directory.
//!
//! The base directory is `~/.mednafen` unless `MEDNAFEN_HOME` is set. Each save
//! file in `sav/` is one entry, named after the file. Save states live in a
//! separate folder and are not included.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Mednafen;

impl Emulator for Mednafen {
    const NAME: &'static str = "Mednafen";
    const ENV_VAR: &'static str = "MEDNAFEN_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.mednafen.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [dirs::home_dir().map(|h| h.join(".mednafen"))];

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join(".mednafen"))];

        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("sav").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let sav = base.join("sav");
        if !sav.is_dir() {
            return Ok(Vec::new());
        }

        let mut games = Vec::new();
        for entry in fs::read_dir(&sav)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || !entry.file_type()?.is_file() {
                continue;
            }
            games.push(Game {
                name,
                save_path: entry.path(),
                files: None,
            });
        }
        Ok(games)
    }
}
