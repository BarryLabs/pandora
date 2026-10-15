use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Rpcs3;

impl Emulator for Rpcs3 {
    const NAME: &'static str = "RPCS3";
    const ENV_VAR: &'static str = "RPCS3_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.rpcs3.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::config_dir().map(|d| d.join("rpcs3")),
            dirs::data_dir().map(|d| d.join("rpcs3")),
            dirs::home_dir().map(|h| h.join(".var/app/net.rpcs3.RPCS3/config/rpcs3")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_dir().map(|d| d.join("RPCS3")),
                dirs::config_dir().map(|d| d.join("RPCS3")),
            ];
            for drive in 'C'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\RPCS3", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\RPCS3", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Emulators\\RPCS3", drive))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/RPCS3"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("dev_hdd0").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();
        let home = base.join("dev_hdd0/home");

        if home.is_dir() {
            for account in std::fs::read_dir(&home)? {
                let account = account?;
                if !account.file_type()?.is_dir() {
                    continue;
                }

                let savedata = account.path().join("savedata");
                if savedata.is_dir() {
                    for entry in std::fs::read_dir(&savedata)? {
                        let entry = entry?;
                        if !entry.file_type()?.is_dir() {
                            continue;
                        }

                        let title_id = entry.file_name().to_string_lossy().to_string();
                        if title_id.len() == 9
                            && title_id.chars().all(|c| c.is_ascii_alphanumeric())
                        {
                            games.push(Game {
                                name: format!("PS3_{}", title_id),
                                save_path: entry.path(),
                                files: None,
                            });
                        }
                    }
                }

                let trophy = account.path().join("trophy");
                if trophy.is_dir() {
                    games.push(Game {
                        name: format!("Trophies_{}", account.file_name().to_string_lossy()),
                        save_path: trophy,
                        files: None,
                    });
                }
            }
        }

        Ok(games)
    }
}
