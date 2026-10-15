use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct MelonDs;

impl Emulator for MelonDs {
    const NAME: &'static str = "melonDS";
    const ENV_VAR: &'static str = "MELONDS_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.melonds.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::config_dir().map(|d| d.join("melonDS")),
            dirs::data_dir().map(|d| d.join("melonDS")),
            dirs::home_dir().map(|h| h.join(".local/share/melonDS")),
            dirs::home_dir().map(|h| h.join(".var/app/net.kuribo64.melonDS/config/melonDS")),
            dirs::home_dir().map(|h| h.join(".var/app/net.kuribo64.melonDS/data/melonDS")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::config_dir().map(|d| d.join("melonDS")),
                dirs::data_dir().map(|d| d.join("melonDS")),
                dirs::document_dir().map(|d| d.join("melonDS")),
            ];
            for drive in 'C'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\melonDS", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\melonDS", drive))));
                c.push(Some(PathBuf::from(format!(
                    "{}:\\Emulators\\melonDS",
                    drive
                ))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/melonDS"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("melonDS.ini").is_file()
            || path.join("firmware.bin").is_file()
            || path.join("nand.bin").is_file()
            || path.join("savestates").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        for (name, rel) in [
            ("Config", "melonDS.ini"),
            ("Firmware", "firmware.bin"),
            ("NAND", "nand.bin"),
            ("SaveStates", "savestates"),
            ("Cheats", "cheats"),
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
