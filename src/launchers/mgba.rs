use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Mgba;

impl Emulator for Mgba {
    const NAME: &'static str = "mGBA";
    const ENV_VAR: &'static str = "MGBA_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.mgba.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::config_dir().map(|d| d.join("mGBA")),
            dirs::data_dir().map(|d| d.join("mGBA")),
            dirs::home_dir().map(|h| h.join(".local/share/mGBA")),
            dirs::home_dir().map(|h| h.join(".var/app/io.mgba.mGBA/config/mGBA")),
            dirs::home_dir().map(|h| h.join(".var/app/io.mgba.mGBA/data/mGBA")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_dir().map(|d| d.join("mGBA")),
                dirs::config_dir().map(|d| d.join("mGBA")),
                dirs::document_dir().map(|d| d.join("mGBA")),
            ];
            for drive in 'C'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\mGBA", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\mGBA", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Emulators\\mGBA", drive))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [
            dirs::home_dir().map(|h| h.join("Library/Application Support/mGBA")),
            dirs::home_dir().map(|h| h.join("Library/Preferences/com.endrift.mgba-macos.plist")),
        ];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("config.ini").is_file()
            || path.join("states").is_dir()
            || path.join("cheats").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        for (name, rel) in [
            ("SaveStates", "states"),
            ("Cheats", "cheats"),
            ("Screenshots", "screenshots"),
            ("Shaders", "shaders"),
            ("Config", "config.ini"),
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

        let saves = base.join("saves");
        if saves.is_dir() {
            games.push(Game {
                name: "Saves".to_string(),
                save_path: saves,
                files: None,
            });
        }

        Ok(games)
    }
}
