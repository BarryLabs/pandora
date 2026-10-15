use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Shadps4;

impl Emulator for Shadps4 {
    const NAME: &'static str = "shadPS4";
    const ENV_VAR: &'static str = "SHADPS4_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.shadps4.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::data_dir().map(|d| d.join("shadPS4")),
            dirs::home_dir().map(|h| h.join(".local/share/shadPS4")),
            dirs::home_dir().map(|h| h.join(".var/app/net.shadps4.shadPS4/data/shadPS4")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_dir().map(|d| d.join("shadPS4")),
                dirs::document_dir().map(|d| d.join("shadPS4")),
                Some(PathBuf::from("C:/Program Files/shadPS4")),
                Some(PathBuf::from("C:/Program Files (x86)/shadPS4")),
            ];
            for drive in 'D'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\shadPS4", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\shadPS4", drive))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/shadPS4"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("user/savedata").exists() || path.join("savedata").exists()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        let saves = if base.join("user/savedata").exists() {
            base.join("user/savedata")
        } else {
            base.join("savedata")
        };

        if saves.exists() {
            for entry in std::fs::read_dir(&saves)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    let serial = entry.file_name().to_string_lossy().to_string();
                    if serial.len() >= 4 && serial.starts_with(|c: char| c.is_ascii_alphabetic()) {
                        games.push(Game {
                            name: format!("PS4_{}", serial),
                            save_path: entry.path(),
                            files: None,
                        });
                    }
                }
            }
        }

        Ok(games)
    }
}
