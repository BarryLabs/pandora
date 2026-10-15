//! ScummVM: save slots and other per-game save files in one save directory.
//!
//! ScummVM writes each game's save slots as `<target>.NNN` (for example
//! `monkey.000`). Each save file is one entry, so one slot can be restored
//! without touching the others. The `timestamps` file, used for cloud sync,
//! is skipped.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ScummVm;

impl Emulator for ScummVm {
    const NAME: &'static str = "ScummVM";
    const ENV_VAR: &'static str = "SCUMMVM_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.scummvm.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        // ScummVM's default save path on Linux is $XDG_DATA_HOME/scummvm/saves.
        #[cfg(target_os = "linux")]
        let candidates = [dirs::data_dir().map(|d| d.join("scummvm/saves"))];

        #[cfg(not(target_os = "linux"))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();
        for entry in fs::read_dir(base)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "timestamps" || !entry.file_type()?.is_file() {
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
