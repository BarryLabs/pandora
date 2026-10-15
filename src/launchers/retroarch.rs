//! RetroArch: save files for every core, read from the save directory that
//! `retroarch.cfg` points to.
//!
//! Each save file is one entry. If RetroArch sorts saves into per-core folders
//! (`sort_savefiles_enable`), the core name is appended to the entry name, so
//! the same file name from two cores stays distinct.
//!
//! Save states are not included; they live in a separate directory.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct RetroArch;

impl Emulator for RetroArch {
    const NAME: &'static str = "RetroArch";
    const ENV_VAR: &'static str = "RETROARCH_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.retroarch.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::config_dir().map(|d| d.join("retroarch")),
            dirs::home_dir().map(|h| h.join(".var/app/org.libretro.RetroArch/config/retroarch")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = [dirs::config_dir().map(|d| d.join("RetroArch"))];

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::config_dir().map(|d| d.join("RetroArch"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("retroarch.cfg").exists() || path.join("saves").exists()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let saves = saves_dir(base);
        if !saves.is_dir() {
            return Ok(Vec::new());
        }

        let mut games = Vec::new();
        for entry in fs::read_dir(&saves)? {
            let entry = entry?;
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();

            if file_name.starts_with('.') {
                continue;
            }

            if entry.file_type()?.is_dir() {
                // A sorted core folder, e.g. saves/Gambatte/Pokemon Red.sav.
                let core = file_name;
                for save in fs::read_dir(&path)? {
                    let save = save?;
                    let save_name = save.file_name().to_string_lossy().to_string();
                    if save.file_type()?.is_file() && !save_name.starts_with('.') {
                        games.push(Game {
                            name: format!("{} [{}]", save_name, core),
                            save_path: save.path(),
                            files: None,
                        });
                    }
                }
            } else if entry.file_type()?.is_file() {
                games.push(Game {
                    name: file_name,
                    save_path: path,
                    files: None,
                });
            }
        }

        Ok(games)
    }
}

/// Resolve the save directory from `savefile_directory` in `retroarch.cfg`.
///
/// `default` (or a missing setting) means `<base>/saves`. A relative path is
/// taken relative to the config directory.
fn saves_dir(base: &Path) -> PathBuf {
    match read_setting(&base.join("retroarch.cfg"), "savefile_directory") {
        Some(dir) if !dir.is_empty() && dir != "default" => {
            let path = PathBuf::from(dir);
            if path.is_absolute() {
                path
            } else {
                base.join(path)
            }
        }
        _ => base.join("saves"),
    }
}

/// Read a `key = "value"` setting from a RetroArch config file.
fn read_setting(cfg: &Path, key: &str) -> Option<String> {
    let text = fs::read_to_string(cfg).ok()?;
    text.lines().find_map(|line| {
        let line = line.trim();
        if line.starts_with('#') {
            return None;
        }
        let (k, v) = line.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches('"').to_string())
    })
}
