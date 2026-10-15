//! Vita3K: PS Vita saves in the virtual `ux0` drive.
//!
//! Saves live at `ux0/user/<user-id>/savedata/<title-id>`. Each title folder is
//! one entry, named after its title ID. Saves for a user other than `00` are
//! labelled with the user ID.
//!
//! The default root is Vita3K's preferences folder (`Vita3K/Vita3K` under the
//! platform data directory). Portable installs keep `ux0` under `portable/fs`,
//! so set `paths.vita3k` or `VITA3K_PATH` for those.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::launchers::Emulator;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Vita3k;

impl Emulator for Vita3k {
    const NAME: &'static str = "Vita3K";
    const ENV_VAR: &'static str = "VITA3K_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.vita3k.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        // SDL pref path (org "Vita3K", app "Vita3K"): $XDG_DATA_HOME/Vita3K/Vita3K
        // on Linux, %APPDATA%\Vita3K\Vita3K on Windows.
        let candidates = [dirs::data_dir().map(|d| d.join("Vita3K").join("Vita3K"))];
        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("ux0").is_dir()
    }

    fn find_games(base: &Path, _config: Option<&Config>) -> Result<Vec<Game>> {
        let users = base.join("ux0").join("user");
        if !users.is_dir() {
            return Ok(Vec::new());
        }

        let mut games = Vec::new();
        for user in fs::read_dir(&users)? {
            let user = user?;
            if !user.file_type()?.is_dir() {
                continue;
            }
            let user_id = user.file_name().to_string_lossy().to_string();
            let savedata = user.path().join("savedata");
            if !savedata.is_dir() {
                continue;
            }

            for title in fs::read_dir(&savedata)? {
                let title = title?;
                if !title.file_type()?.is_dir() {
                    continue;
                }
                let title_id = title.file_name().to_string_lossy().to_string();
                let name = if user_id == "00" {
                    title_id
                } else {
                    format!("{} [user {}]", title_id, user_id)
                };
                games.push(Game {
                    name,
                    save_path: title.path(),
                    files: None,
                });
            }
        }
        Ok(games)
    }
}
