use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Mupen64Plus;

impl Emulator for Mupen64Plus {
    const NAME: &'static str = "Mupen64Plus";
    const ENV_VAR: &'static str = "MUPEN64PLUS_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.mupen64plus.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::data_dir().map(|d| d.join("mupen64plus")),
            dirs::config_dir().map(|d| d.join("mupen64plus")),
            dirs::home_dir().map(|h| h.join(".local/share/mupen64plus")),
            dirs::home_dir().map(|h| h.join(".config/mupen64plus")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_dir().map(|d| d.join("Mupen64Plus")),
                dirs::config_dir().map(|d| d.join("Mupen64Plus")),
                dirs::document_dir().map(|d| d.join("Mupen64Plus")),
            ];
            for drive in 'C'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\Mupen64Plus", drive))));
                c.push(Some(PathBuf::from(format!(
                    "{}:\\Games\\Mupen64Plus",
                    drive
                ))));
                c.push(Some(PathBuf::from(format!(
                    "{}:\\Emulators\\Mupen64Plus",
                    drive
                ))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates =
            [dirs::home_dir().map(|h| h.join("Library/Application Support/Mupen64Plus"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("save").is_dir()
            || path.join("states").is_dir()
            || path.join("mupen64plus.cfg").is_file()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        for (name, rel) in [
            ("NativeSaves", "save"),
            ("SaveStates", "states"),
            ("Cheats", "cheats"),
            ("Screenshots", "screenshots"),
            ("Config", "mupen64plus.cfg"),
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
