use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct Azahar;

impl Emulator for Azahar {
    const NAME: &'static str = "Azahar";
    const ENV_VAR: &'static str = "AZAHAR_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.azahar.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        // Azahar keeps its user data in `azahar-emu`. The Flatpak app is
        // org.azahar_emu.Azahar.
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::data_dir().map(|d| d.join("azahar-emu")),
            dirs::config_dir().map(|d| d.join("azahar-emu")),
            dirs::home_dir().map(|h| h.join(".var/app/org.azahar_emu.Azahar/data/azahar-emu")),
            dirs::home_dir().map(|h| h.join(".var/app/org.azahar_emu.Azahar/config/azahar-emu")),
            dirs::data_dir().map(|d| d.join("lime3ds-emu")),
            dirs::config_dir().map(|d| d.join("lime3ds-emu")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::data_dir().map(|d| d.join("Azahar")),
                dirs::config_dir().map(|d| d.join("Azahar")),
                dirs::data_local_dir().map(|d| d.join("Azahar")),
                dirs::data_dir().map(|d| d.join("Lime3DS")),
            ];
            for drive in 'C'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\azahar", drive))));
                c.push(Some(PathBuf::from(format!("{}:\\Games\\azahar", drive))));
                c.push(Some(PathBuf::from(format!(
                    "{}:\\Emulators\\azahar",
                    drive
                ))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Azahar"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("sdmc").is_dir()
            || path.join("nand").is_dir()
            || path.join("config/qt-config.ini").is_file()
            || path.join("config.ini").is_file()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = Vec::new();

        // 3DS saves are encrypted per console, so the whole `sdmc` and `nand`
        // folders are backed up. The per-game folders are only listed.
        let sdmc = base.join("sdmc");
        if sdmc.is_dir() {
            games.push(Game::new("SDMC", sdmc.clone()));

            // List the individual title folders, if we can.
            let nintendo_3ds = sdmc.join("Nintendo 3DS");
            if nintendo_3ds.is_dir() {
                for id0 in std::fs::read_dir(&nintendo_3ds)? {
                    let id0 = id0?;
                    if !id0.file_type()?.is_dir() {
                        continue;
                    }

                    let id0_path = id0.path();
                    for id1 in std::fs::read_dir(&id0_path)? {
                        let id1 = id1?;
                        if !id1.file_type()?.is_dir() {
                            continue;
                        }

                        let title = id1.path().join("title/00040000");
                        if title.is_dir() {
                            for entry in std::fs::read_dir(&title)? {
                                let entry = entry?;
                                if !entry.file_type()?.is_dir() {
                                    continue;
                                }

                                let title_id_low = entry.file_name().to_string_lossy().to_string();
                                if title_id_low.len() == 8
                                    && title_id_low.chars().all(|c| c.is_ascii_hexdigit())
                                {
                                    let data = entry.path().join("data");
                                    if data.is_dir() {
                                        games.push(Game::new(format!("3DS_{title_id_low}"), data));
                                    }
                                }
                            }
                        }

                        let extdata = id1.path().join("extdata/00000000");
                        if extdata.is_dir() {
                            games.push(Game::new(
                                format!("ExtData_{}", id1.file_name().to_string_lossy()),
                                extdata,
                            ));
                        }
                    }
                }
            }
        }

        let nand = base.join("nand");
        if nand.is_dir() {
            games.push(Game::new("NAND", nand));
        }

        let sysdata = base.join("sysdata");
        if sysdata.is_dir() {
            games.push(Game::new("SysData", sysdata));
        }

        for (name, rel) in [
            ("Config", "config/qt-config.ini"),
            ("ConfigLegacy", "config.ini"),
            ("Cheats", "cheats"),
            ("Screenshots", "screenshots"),
        ] {
            let p = base.join(rel);
            if p.exists() {
                games.push(Game::new(name, p));
            }
        }

        Ok(games)
    }
}
