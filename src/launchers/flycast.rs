use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Flycast;

impl Emulator for Flycast {
    const NAME: &'static str = "Flycast";
    const ENV_VAR: &'static str = "FLYCAST_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.flycast.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::config_dir().map(|d| d.join("flycast")),
            dirs::data_dir().map(|d| d.join("flycast")),
            dirs::home_dir().map(|h| h.join(".local/share/flycast")),
            dirs::home_dir().map(|h| h.join(".config/flycast")),
            dirs::home_dir().map(|h| h.join(".var/app/org.flycast.Flycast/config/flycast")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_local_dir().map(|d| d.join("flycast")),
                dirs::config_dir().map(|d| d.join("flycast")),
                dirs::data_dir().map(|d| d.join("flycast")),
                dirs::document_dir().map(|d| d.join("flycast")),
            ];
            for drive in 'C'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\flycast", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\flycast", drive))));
                c.push(Some(PathBuf::from(format!(
                    "{}:\\Emulators\\flycast",
                    drive
                ))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/flycast"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("data").is_dir()
            || path.join("flycast.cfg").is_file()
            || path.join("emu.cfg").is_file()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        // Flycast keeps VMU saves, Naomi/Atomiswave EEPROM, and system files in
        // the `data` directory. Savestates also live there by default.
        let data = base.join("data");
        if data.is_dir() {
            // VMU saves are per-controller-port files like vmu_save_A1.bin
            for entry in std::fs::read_dir(&data)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("vmu_save_") && name.ends_with(".bin") {
                    games.push(Game {
                        name: format!("VMU_{}", name.trim_end_matches(".bin")),
                        save_path: entry.path(),
                        files: None,
                    });
                }
            }

            // Dreamcast system data (flash + nvram)
            for (name, rel) in [("Flash", "dc/flash.bin"), ("NVRAM", "dc/nvmem.bin")] {
                let p = data.join(rel);
                if p.exists() {
                    games.push(Game {
                        name: name.to_string(),
                        save_path: p,
                        files: None,
                    });
                }
            }

            // Savestates folder
            let states = data.join("states");
            if states.is_dir() {
                games.push(Game {
                    name: "SaveStates".to_string(),
                    save_path: states,
                    files: None,
                });
            }
        }

        // Config file
        for (name, rel) in [("Config", "flycast.cfg"), ("ConfigLegacy", "emu.cfg")] {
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
