use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Dolphin;

impl Emulator for Dolphin {
    const NAME: &'static str = "Dolphin";
    const ENV_VAR: &'static str = "DOLPHIN_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.dolphin.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::data_dir().map(|d| d.join("dolphin-emu")),
            dirs::home_dir().map(|h| h.join(".local/share/dolphin-emu")),
            dirs::home_dir()
                .map(|h| h.join(".var/app/org.DolphinEmu.dolphin-emu/data/dolphin-emu")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::document_dir().map(|d| d.join("Dolphin Emulator")),
                dirs::data_dir().map(|d| d.join("dolphin-emu")),
            ];
            for drive in 'D'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\Dolphin Emulator", drive))));
            }
            c
        };

        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Dolphin"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("GC").exists() || path.join("Wii").exists()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        let gc = base.join("GC");
        if gc.exists() {
            for region in std::fs::read_dir(&gc)? {
                let region = region?;
                if !region.file_type()?.is_dir() {
                    continue;
                }
                let region_path = region.path();
                let region_name = region.file_name().to_string_lossy().to_string();

                if region_name.starts_with("Card ") {
                    games.push(Game {
                        name: format!("GC_{}", region_name.replace(' ', "_")),
                        save_path: region_path,
                    });
                } else {
                    for card in std::fs::read_dir(&region_path)? {
                        let card = card?;
                        if !card.file_type()?.is_dir() {
                            continue;
                        }
                        let card_name = card.file_name().to_string_lossy().to_string();
                        if card_name.starts_with("Card ") {
                            games.push(Game {
                                name: format!("GC_{}_{}", region_name, card_name.replace(' ', "_")),
                                save_path: card.path(),
                            });
                        }
                    }
                }
            }
        }

        let gba = base.join("GBA");
        if gba.exists() {
            let gba_saves = if gba.join("Saves").exists() {
                gba.join("Saves")
            } else {
                gba
            };
            for entry in std::fs::read_dir(&gba_saves)? {
                let entry = entry?;
                if !entry.file_type()?.is_file() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".sav") || name.ends_with(".srm") {
                    let stem = name.split('.').next().unwrap_or(&name);
                    games.push(Game {
                        name: format!("GBA_{}", stem),
                        save_path: entry.path(),
                    });
                }
            }
        }

        let wii = base.join("Wii/title");
        if wii.exists() {
            for high in std::fs::read_dir(&wii)? {
                let high = high?;
                if !high.file_type()?.is_dir() {
                    continue;
                }
                let high_name = high.file_name().to_string_lossy().to_string();
                for low in std::fs::read_dir(high.path())? {
                    let low = low?;
                    if !low.file_type()?.is_dir() {
                        continue;
                    }
                    let low_name = low.file_name().to_string_lossy().to_string();
                    games.push(Game {
                        name: format!("Wii_{}{}", high_name, low_name),
                        save_path: low.path(),
                    });
                }
            }
        }

        Ok(games)
    }
}
