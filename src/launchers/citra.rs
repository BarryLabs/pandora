use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct Citra;

impl Emulator for Citra {
    const NAME: &'static str = "Citra";
    const ENV_VAR: &'static str = "CITRA_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.citra.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::data_dir().map(|d| d.join("citra-emu")),
            dirs::home_dir().map(|h| h.join(".local/share/citra-emu")),
            dirs::home_dir().map(|h| h.join(".var/app/org.citra_emu.citra/data/citra-emu")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_dir().map(|d| d.join("Citra")),
                dirs::config_dir().map(|d| d.join("Citra")),
            ];
            for drive in 'D'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\Citra", drive))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Citra"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("sdmc").exists() || path.join("nand").exists()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        let sdmc = base.join("sdmc");
        if sdmc.exists() {
            let n3ds = sdmc.join("Nintendo 3DS");
            if n3ds.exists() {
                for entry in WalkDir::new(&n3ds).min_depth(1).max_depth(10) {
                    let entry = entry?;
                    if entry.file_name() == "data" && entry.file_type().is_dir() {
                        let path = entry.path();
                        if let (Some(low), Some(high)) = (
                            path.parent().and_then(|p| p.file_name()),
                            path.parent()
                                .and_then(|p| p.parent())
                                .and_then(|p| p.file_name()),
                        ) {
                            let low_str = low.to_string_lossy();
                            let high_str = high.to_string_lossy();
                            if low_str.len() == 16 && high_str.len() == 16 {
                                games.push(Game {
                                    name: format!("3DS_{}_{}", &high_str[..8], &low_str[..8]),
                                    save_path: path.to_path_buf(),
                                    files: None,
                                });
                            }
                        }
                    }
                }
            }

            if !games
                .iter()
                .any(|g| g.name.starts_with("3DS_") && g.name.len() > 8)
            {
                games.push(Game {
                    name: "3DS_SDMC".to_string(),
                    save_path: sdmc,
                    files: None,
                });
            }
        }

        let nand = base.join("nand");
        if nand.exists() {
            games.push(Game {
                name: "3DS_NAND".to_string(),
                save_path: nand,
                files: None,
            });
        }

        let states = base.join("states");
        if states.exists() {
            let mut found_states = false;
            for entry in std::fs::read_dir(&states)? {
                let entry = entry?;
                if !entry.file_type()?.is_file() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".cst") {
                    found_states = true;
                    let stem = name.trim_end_matches(".cst");
                    games.push(Game {
                        name: format!("State_{}", stem),
                        save_path: entry.path(),
                        files: None,
                    });
                }
            }
            if !found_states {
                games.push(Game {
                    name: "States".to_string(),
                    save_path: states,
                    files: None,
                });
            }
        }

        Ok(games)
    }
}
