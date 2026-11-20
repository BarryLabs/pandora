//! MAME: NVRAM saves in the `nvram` folder of its data directory.
//!
//! Each machine folder or file is one entry.
//!
//! Pandora looks in `~/.mame`, which is a convention rather than a MAME
//! default. For anywhere else, set `paths.mame` or `MAME_PATH`.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::{Emulator, named_entries};
use anyhow::Result;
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

        // A machine folder or a single .nv file.
        named_entries(
            &nvram,
            |kind| kind.is_dir() || kind.is_file(),
            str::to_string,
        )
    }
}
