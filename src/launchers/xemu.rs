use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Xemu;

impl Emulator for Xemu {
    const NAME: &'static str = "xemu";
    const ENV_VAR: &'static str = "XEMU_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.xemu.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::data_dir().map(|d| d.join("xemu/xemu")),
            dirs::config_dir().map(|d| d.join("xemu/xemu")),
            dirs::home_dir().map(|h| h.join(".local/share/xemu/xemu")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_dir().map(|d| d.join("xemu/xemu")),
                dirs::config_dir().map(|d| d.join("xemu/xemu")),
                dirs::document_dir().map(|d| d.join("xemu/xemu")),
            ];
            for drive in 'C'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\xemu", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\xemu\\xemu", drive))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates =
            [dirs::home_dir().map(|h| h.join("Library/Application Support/xemu/xemu"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("eeprom.bin").is_file()
            || path.join("xbox_hdd.qcow2").is_file()
            || path.join("xemu.toml").is_file()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        // xemu stores everything inside its data directory: EEPROM, hard disk
        // image, and config. Saves live inside the HDD image, so we back up the
        // whole directory as one unit.
        for (name, rel) in [
            ("EEPROM", "eeprom.bin"),
            ("HardDisk", "xbox_hdd.qcow2"),
            ("Config", "xemu.toml"),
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
