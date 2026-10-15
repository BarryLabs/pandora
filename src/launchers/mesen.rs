//! Mesen (Mesen2): battery saves in the `Saves` folder of its home folder.
//!
//! Mesen2 writes each battery save as `<rom name><extension>` (for example
//! `Zelda.srm`) into `<home>/Saves`. The home folder is `~/.config/Mesen2` on
//! Linux, `Documents/Mesen2` on Windows, and the application folder in portable
//! mode. Each save file is one entry. Save states are not included.
//!
//! Mesen2 can be configured to use a different save folder, and Pandora does
//! not read that setting. Point `paths.mesen` or `MESEN_PATH` at the home folder,
//! or at the `Saves` folder if it has been moved.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::{Emulator, flat_save_files};
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Mesen;

impl Emulator for Mesen {
    const NAME: &'static str = "Mesen";
    const ENV_VAR: &'static str = "MESEN_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.mesen.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [dirs::config_dir().map(|d| d.join("Mesen2"))];

        #[cfg(target_os = "windows")]
        let candidates = [dirs::document_dir().map(|d| d.join("Mesen2"))];

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::config_dir().map(|d| d.join("Mesen2"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("Saves").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let saves = base.join("Saves");
        if !saves.is_dir() {
            return Ok(Vec::new());
        }
        flat_save_files(&saves)
    }
}
