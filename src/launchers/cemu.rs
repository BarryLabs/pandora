use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Cemu;

impl Emulator for Cemu {
    const NAME: &'static str = "Cemu";
    const ENV_VAR: &'static str = "CEMU_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.cemu.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::data_dir().map(|d| d.join("Cemu")),
            dirs::home_dir().map(|h| h.join(".local/share/Cemu")),
            dirs::home_dir().map(|h| h.join(".var/app/info.cemu.Cemu/data/Cemu")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_dir().map(|d| d.join("Cemu")),
                dirs::config_dir().map(|d| d.join("Cemu")),
                dirs::home_dir().map(|h| h.join("Cemu")),
                Some(PathBuf::from("C:/Program Files/Cemu")),
                Some(PathBuf::from("C:/Program Files (x86)/Cemu")),
            ];
            for drive in 'D'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\Cemu", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\Cemu", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Emulators\\Cemu", drive))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Cemu"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("mlc01/usr/save").exists() || path.join("mlc01").exists()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        let saves = base.join("mlc01/usr/save");
        if saves.exists() {
            for account in std::fs::read_dir(&saves)? {
                let account = account?;
                if !account.file_type()?.is_dir() {
                    continue;
                }

                for entry in std::fs::read_dir(account.path())? {
                    let entry = entry?;
                    if !entry.file_type()?.is_dir() {
                        continue;
                    }

                    let title_id = entry.file_name().to_string_lossy().to_string();
                    if title_id.len() == 16 && title_id.chars().all(|c| c.is_ascii_hexdigit()) {
                        games.push(Game {
                            name: format!("WiiU_{}", title_id),
                            save_path: entry.path(),
                            files: None,
                        });
                    }
                }
            }
        }

        let shader_cache = base.join("shaderCache");
        if shader_cache.exists() {
            games.push(Game {
                name: "ShaderCache".to_string(),
                save_path: shader_cache,
                files: None,
            });
        }

        Ok(games)
    }
}
