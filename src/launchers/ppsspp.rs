use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Ppsspp;

impl Emulator for Ppsspp {
    const NAME: &'static str = "PPSSPP";
    const ENV_VAR: &'static str = "PPSSPP_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.ppsspp.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::config_dir().map(|d| d.join("ppsspp")),
            dirs::data_dir().map(|d| d.join("ppsspp")),
            dirs::home_dir().map(|h| h.join(".var/app/org.ppsspp.PPSSPP/config/ppsspp")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::document_dir().map(|d| d.join("PPSSPP")),
                dirs::data_dir().map(|d| d.join("PPSSPP")),
                dirs::config_dir().map(|d| d.join("PPSSPP")),
            ];
            for drive in 'C'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\PPSSPP", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\PPSSPP", drive))));
                c.push(Some(PathBuf::from(format!(
                    "{}:\\Emulators\\PPSSPP",
                    drive
                ))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/PPSSPP"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("PSP/SAVEDATA").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();
        let psp = base.join("PSP");
        let savedata = psp.join("SAVEDATA");

        if savedata.is_dir() {
            for entry in std::fs::read_dir(&savedata)? {
                let entry = entry?;
                if !entry.file_type()?.is_dir() {
                    continue;
                }

                let game_id = entry.file_name().to_string_lossy().to_string();
                if game_id.len() >= 8 && game_id.chars().all(|c| c.is_ascii_alphanumeric()) {
                    games.push(Game {
                        name: format!("PSP_{}", game_id),
                        save_path: entry.path(),
                        files: None,
                    });
                }
            }
        }

        for (name, rel) in [
            ("SaveStates", "PPSSPP_STATE"),
            ("Settings", "SYSTEM"),
            ("Screenshots", "SCREENSHOT"),
            ("Cheats", "CHEATS"),
        ] {
            let p = psp.join(rel);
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
