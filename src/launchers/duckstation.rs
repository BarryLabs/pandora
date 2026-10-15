use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct DuckStation;

impl Emulator for DuckStation {
    const NAME: &'static str = "DuckStation";
    const ENV_VAR: &'static str = "DUCKSTATION_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.duckstation.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::config_dir().map(|d| d.join("duckstation")),
            dirs::data_dir().map(|d| d.join("duckstation")),
            dirs::home_dir()
                .map(|h| h.join(".var/app/org.duckstation.DuckStation/config/duckstation")),
            dirs::home_dir()
                .map(|h| h.join(".var/app/org.duckstation.DuckStation/data/duckstation")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_local_dir().map(|d| d.join("DuckStation")),
                dirs::document_dir().map(|d| d.join("DuckStation")),
                dirs::config_dir().map(|d| d.join("DuckStation")),
                dirs::data_dir().map(|d| d.join("DuckStation")),
            ];
            for drive in 'C'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\DuckStation", drive))));
                c.push(Some(PathBuf::from(format!(
                    "{}:\\Games\\DuckStation",
                    drive
                ))));
                c.push(Some(PathBuf::from(format!(
                    "{}:\\Emulators\\DuckStation",
                    drive
                ))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates =
            [dirs::home_dir().map(|h| h.join("Library/Application Support/DuckStation"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("memcards").exists()
            || path.join("savestates").exists()
            || path.join("settings.ini").exists()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        for (name, rel) in [
            ("MemoryCards", "memcards"),
            ("SaveStates", "savestates"),
            ("BIOS", "bios"),
            ("Settings", "settings.ini"),
        ] {
            let p = base.join(rel);
            if p.exists() {
                games.push(Game {
                    name: name.to_string(),
                    save_path: p,
                    files: None,
                });
            }
        }

        Ok(games)
    }
}
