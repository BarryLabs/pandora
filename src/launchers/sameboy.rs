//! SameBoy: battery saves (`<rom>.sav`) written next to each Game Boy ROM.
//!
//! SameBoy has no save folder, so saves are found by scanning a ROM library.
//! Set `paths.sameboy` or `SAMEBOY_PATH` to the folder that holds your ROMs.
//! A `.sav` file counts only if a `.gb` or `.gbc` ROM with the same name sits
//! beside it. Each save is one entry, named by its path inside the library, so
//! saves with the same file name in different folders stay distinct.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// How deep to look inside the ROM library.
const MAX_DEPTH: usize = 8;

pub struct SameBoy;

impl Emulator for SameBoy {
    const NAME: &'static str = "SameBoy";
    const ENV_VAR: &'static str = "SAMEBOY_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.sameboy.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        // No default location: SameBoy saves beside each ROM.
        Vec::new()
    }

    fn validate(path: &Path) -> bool {
        path.is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        for entry in WalkDir::new(base).max_depth(MAX_DEPTH).follow_links(false) {
            // An unreadable folder should not stop the whole library scan.
            let Ok(entry) = entry else { continue };
            if !entry.file_type().is_file() || !has_extension(entry.path(), "sav") {
                continue;
            }
            if !has_rom_beside(entry.path()) {
                continue;
            }

            let name = entry
                .path()
                .strip_prefix(base)
                .unwrap_or(entry.path())
                .to_string_lossy()
                .replace('\\', "/");
            games.push(Game {
                name,
                save_path: entry.path().to_path_buf(),
                files: None,
            });
        }

        Ok(games)
    }
}

fn has_extension(path: &Path, ext: &str) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// True if a `.gb` or `.gbc` ROM with the same stem sits in the same folder.
fn has_rom_beside(sav: &Path) -> bool {
    let (Some(dir), Some(stem)) = (sav.parent(), sav.file_stem()) else {
        return false;
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(|e| e.ok()).any(|e| {
        let path = e.path();
        path.is_file()
            && path.file_stem() == Some(stem)
            && (has_extension(&path, "gb") || has_extension(&path, "gbc"))
    })
}
