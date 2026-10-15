use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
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
                    if name.ends_with(".ps2") || name.ends_with(".mcr") || name.ends_with(".mcd") {
                        let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&name);
                        games.push(Game {
                            name: format!("Memcard_{}", stem),
                            save_path: path,
                            files: None,
                        });
                    }
                } else if entry.file_type()?.is_dir() {
                    let folder = entry.file_name().to_string_lossy().to_string();
                    for sub in std::fs::read_dir(&path)? {
                        let sub = sub?;
                        if !sub.file_type()?.is_file() {
                            continue;
                        }
                        let sub_name = sub.file_name().to_string_lossy().to_string();
                        if sub_name.ends_with(".ps2") {
                            let stem = sub_name.trim_end_matches(".ps2");
                            games.push(Game {
                                name: format!("Memcard_{}_{}", folder, stem),
                                save_path: sub.path(),
                                files: None,
                            });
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
                if name.ends_with(".p2s") {
                    let stem = name.trim_end_matches(".p2s");
                    games.push(Game {
                        name: format!("State_{}", stem),
                        save_path: entry.path(),
                        files: None,
                    });
                }
            }
        }

        Ok(games)
    }
}
