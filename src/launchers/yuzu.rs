use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use crate::titledb;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Yuzu;

impl Emulator for Yuzu {
    const NAME: &'static str = "Yuzu";
    const ENV_VAR: &'static str = "YUZU_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.yuzu.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::data_dir().map(|d| d.join("yuzu")),
            dirs::home_dir().map(|h| h.join(".local/share/yuzu")),
            dirs::home_dir().map(|h| h.join(".var/app/org.yuzu_emu.yuzu/data/yuzu")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_dir().map(|d| d.join("yuzu")),
                dirs::document_dir().map(|d| d.join("yuzu")),
            ];
            for drive in 'D'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\yuzu", drive))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/yuzu"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("nand/user/save").exists()
    }

    fn find_games(base: &Path, config: Option<&Config>) -> Result<Vec<Game>> {
        let db = config.and_then(|c| c.title_db.as_ref());

        let mut games = Vec::new();
        let saves = base.join("nand/user/save");

        if saves.exists() {
            for entry in std::fs::read_dir(&saves)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    let title_id = entry.file_name().to_string_lossy().to_string();
                    let name = titledb::resolve_name(db, crate::cli::Launcher::Yuzu, &title_id);
                    let display_name = if name == title_id {
                        format!("Switch_{}", title_id)
                    } else {
                        format!("{} [{}]", name, title_id)
                    };
                    games.push(Game {
                        name: display_name,
                        save_path: entry.path(),
                        files: None,
                    });
                }
            }
        }

        Ok(games)
    }
}
