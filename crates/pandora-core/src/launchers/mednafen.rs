//! Mednafen: battery saves and memory cards in the `sav` folder of its base
//! directory.
//!
//! Each save file is one entry. Save states are not included.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::{Emulator, flat_save_files};
use anyhow::Result;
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

        flat_save_files(&sav)
    }
}
