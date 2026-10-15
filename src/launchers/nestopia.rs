//! Nestopia: battery saves in a save folder you choose.
//!
//! Nestopia's Windows build writes `<game name>.sav` into a save directory,
//! which defaults to a `save` folder next to the application. Pandora cannot
//! find that folder on its own, so set `paths.nestopia` or `NESTOPIA_PATH` to
//! the save folder. Each save file is one entry.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::{Emulator, flat_save_files};
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Nestopia;

impl Emulator for Nestopia {
    const NAME: &'static str = "Nestopia";
    const ENV_VAR: &'static str = "NESTOPIA_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.nestopia.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        // No default location can be found automatically.
        Vec::new()
    }

    fn validate(path: &Path) -> bool {
        path.is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        flat_save_files(base)
    }
}
