use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::{Emulator, file_stem, name_has_extension};
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Pcsx2;

impl Emulator for Pcsx2 {
    const NAME: &'static str = "PCSX2";
    const ENV_VAR: &'static str = "PCSX2_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.pcsx2.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::config_dir().map(|d| d.join("PCSX2")),
            dirs::home_dir().map(|h| h.join(".config/PCSX2")),
            dirs::home_dir().map(|h| h.join(".var/app/net.pcsx2.PCSX2/config/PCSX2")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::document_dir().map(|d| d.join("PCSX2")),
                dirs::data_dir().map(|d| d.join("PCSX2")),
                Some(PathBuf::from("C:/Program Files/PCSX2")),
            ];
            for drive in 'D'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\PCSX2", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\PCSX2", drive))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/PCSX2"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("memcards").exists()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        let memcards = base.join("memcards");
        if memcards.exists() {
            for entry in std::fs::read_dir(&memcards)? {
                let entry = entry?;
                let path = entry.path();

                if entry.file_type()?.is_file() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name_has_extension(&name, "ps2")
                        || name_has_extension(&name, "mcr")
                        || name_has_extension(&name, "mcd")
                    {
                        let stem = name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s);
                        games.push(Game::new(format!("Memcard_{stem}"), path));
                    }
                } else if entry.file_type()?.is_dir() {
                    let folder = entry.file_name().to_string_lossy().to_string();
                    for sub in std::fs::read_dir(&path)? {
                        let sub = sub?;
                        if !sub.file_type()?.is_file() {
                            continue;
                        }
                        let sub_name = sub.file_name().to_string_lossy().to_string();
                        if name_has_extension(&sub_name, "ps2") {
                            let stem = file_stem(&sub_name);
                            games.push(Game::new(format!("Memcard_{folder}_{stem}"), sub.path()));
                        }
                    }
                }
            }
        }

        let sstates = base.join("sstates");
        if sstates.exists() {
            for entry in std::fs::read_dir(&sstates)? {
                let entry = entry?;
                if !entry.file_type()?.is_file() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                if name_has_extension(&name, "p2s") {
                    let stem = file_stem(&name);
                    games.push(Game::new(format!("State_{stem}"), entry.path()));
                }
            }
        }

        Ok(games)
    }
}
