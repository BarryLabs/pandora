//! ares: save files in the saves folder set in ares' settings.
//!
//! ares writes saves next to each ROM by default, so this only works once you
//! point it at a saves folder (Settings, then Paths, then Saves). Set
//! `paths.ares` or `ARES_PATH` to that folder.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Ares;

impl Emulator for Ares {
    const NAME: &'static str = "ares";
    const ENV_VAR: &'static str = "ARES_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.ares.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        // No default: ares keeps saves beside the ROM unless a saves folder is set.
        Vec::new()
    }

    fn validate(path: &Path) -> bool {
        path.is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();
        for entry in fs::read_dir(base)? {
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
