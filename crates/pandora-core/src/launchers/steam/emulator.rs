//! The Steam launcher, as Pandora's `Emulator`.

use super::library::discover_all_libraries_from;
use super::saves::find_steam_save_folders;
use super::{Config, Emulator, EmulatorPaths, Game, Path, PathBuf, Result, SteamMode};

/// How far down the libraries are looked for.
pub(super) const MAX_DEPTH: usize = 4;

/// The folders that are never worth looking in.
///
/// Only Linux has folders like these at the top, but the list does no harm
/// anywhere else.
pub(super) const SKIP_SYSTEM_DIRS: &[&str] =
    &["proc", "sys", "dev", "run", "boot", "efi", "tmp", "var/tmp"];

pub struct Steam;

impl Emulator for Steam {
    const NAME: &'static str = "Steam";
    const ENV_VAR: &'static str = "STEAM_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.steam.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        let mut candidates = Vec::new();

        #[cfg(target_os = "linux")]
        {
            if let Some(home) = dirs::home_dir() {
                candidates.extend([
                    home.join(".local/share/Steam"),
                    home.join(".steam/steam"),
                    home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
                    home.join("snap/steam/common/.local/share/Steam"),
                ]);
            }
        }

        #[cfg(target_os = "windows")]
        {
            candidates.extend([
                PathBuf::from("C:/Program Files (x86)/Steam"),
                PathBuf::from("C:/Program Files/Steam"),
            ]);
        }

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        {
            if let Some(home) = dirs::home_dir() {
                candidates.push(home.join("Library/Application Support/Steam"));
            }
        }

        // The other systems keep it in the same place as Linux does.
        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        {
            if let Some(home) = dirs::home_dir() {
                candidates.extend([home.join(".local/share/Steam"), home.join(".steam/steam")]);
            }
        }

        candidates
    }

    fn validate(path: &Path) -> bool {
        path.join("steamapps").exists()
    }

    fn find_games(base: &Path, config: Option<&Config>) -> Result<Vec<Game>> {
        let steam_mode = config.map(|c| c.backup.steam_mode).unwrap_or_default();
        if steam_mode == SteamMode::Saves {
            find_steam_save_folders(base, config.and_then(|c| c.title_db.as_ref()))
        } else {
            discover_all_libraries_from(base)
        }
    }
}
