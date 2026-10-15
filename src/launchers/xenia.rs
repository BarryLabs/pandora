use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Xenia;

impl Emulator for Xenia {
    const NAME: &'static str = "Xenia";
    const ENV_VAR: &'static str = "XENIA_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.xenia.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                Some(PathBuf::from("C:/Program Files/Xenia")),
                Some(PathBuf::from("C:/Program Files (x86)/Xenia")),
                dirs::document_dir().map(|d| d.join("Xenia")),
                dirs::data_local_dir().map(|d| d.join("Xenia")),
            ];
            for drive in 'D'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\Xenia", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\Xenia", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Emulators\\Xenia", drive))));
            }
            c
        };

        #[cfg(not(target_os = "windows"))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("content").is_dir() || path.join("xenia.config.toml").is_file()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        let content = base.join("content");
        if content.is_dir() {
            for entry in std::fs::read_dir(&content)? {
                let entry = entry?;
                if !entry.file_type()?.is_dir() {
                    continue;
                }

                let title_id = entry.file_name().to_string_lossy().to_string();
                if title_id.len() == 8 && title_id.chars().all(|c| c.is_ascii_hexdigit()) {
                    games.push(Game {
                        name: format!("X360_{}", title_id),
                        save_path: entry.path(),
                        files: None,
                    });
                }
            }
        }

        for (name, rel) in [
            ("Cache", "cache"),
            ("Config", "xenia.config.toml"),
            ("Patches", "patches"),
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
