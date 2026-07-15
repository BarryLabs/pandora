use crate::Game;
use crate::config::{Config, EmulatorPaths};
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub mod cemu;
pub mod citra;
pub mod citron;
pub mod dolphin;
pub mod pcsx2;
pub mod shadps4;
pub mod steam;
pub mod torzu;
pub mod yuzu;

/// Per-emulator contract used to discover and enumerate save data.
pub trait Emulator {
    /// Human-readable name (e.g. `"Cemu"`).
    const NAME: &'static str;

    /// Environment variable override (e.g. `"CEMU_PATH"`).
    const ENV_VAR: &'static str;

    /// Return the optional path configured in `Config`.
    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf>;

    /// Platform-specific candidate paths.
    fn candidate_paths() -> Vec<PathBuf>;

    /// Validate that a candidate path actually contains emulator data.
    fn validate(path: &Path) -> bool;

    /// Enumerate individual games/save folders under a validated base path.
    fn find_games(base: &Path) -> Result<Vec<Game>>;
}

/// Resolve the active save directory for an emulator, in priority order:
/// 1. `$<EMULATOR>_PATH` environment variable
/// 2. Configured path in `Config`
/// 3. Platform-specific default candidates
pub fn get_save_location<E: Emulator>(config: Option<&Config>) -> Option<PathBuf> {
    if let Ok(path) = std::env::var(E::ENV_VAR) {
        let path = PathBuf::from(path);
        if E::validate(&path) {
            return Some(path);
        }
    }

    if let Some(cfg) = config
        && let Some(path) = E::config_path(&cfg.paths)
        && E::validate(path)
    {
        return Some(path.clone());
    }

    E::candidate_paths().into_iter().find(|p| E::validate(p))
}

/// Find all games/saves for an emulator.
pub fn find_games<E: Emulator>(config: Option<&Config>) -> Result<Vec<Game>> {
    let base = get_save_location::<E>(config).with_context(|| {
        format!(
            "{} save directory not found. Try setting {} or adding to config file...",
            E::NAME,
            E::ENV_VAR
        )
    })?;
    let mut games = E::find_games(&base)?;
    games.sort_by_key(|g| g.name.to_lowercase());
    Ok(games)
}

/// Print discovered games/saves for an emulator.
pub fn list_games<E: Emulator>(config: Option<&Config>) -> Result<()> {
    let games = find_games::<E>(config)?;
    if games.is_empty() {
        println!("No {} saves found...", E::NAME);
    } else {
        for game in games {
            let tag = if game.save_path.is_file() {
                "[file]"
            } else {
                "[dir]"
            };
            println!("{} {} ({})", game.name, tag, game.save_path.display());
        }
    }
    Ok(())
}
