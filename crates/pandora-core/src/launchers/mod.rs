//! Finding the save files of each supported emulator.

use crate::Game;
use crate::config::{Config, EmulatorPaths};
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub mod ares;
pub mod azahar;
pub mod bottles;
pub mod cemu;
pub mod citra;
pub mod citron;
pub mod dolphin;
pub mod duckstation;
pub mod eden;
pub mod flycast;
pub mod lutris;
pub mod mame;
pub mod mednafen;
pub mod melonds;
pub mod mesen;
pub mod mgba;
pub mod mupen64plus;
pub mod nestopia;
pub mod pcsx2;
pub mod ppsspp;
pub mod retroarch;
pub mod rpcs3;
pub mod sameboy;
pub mod scummvm;
pub mod shadps4;
pub mod steam;
pub mod torzu;
pub mod vita3k;
pub mod xemu;
pub mod xenia;
pub mod yuzu;

/// How one emulator's saves are found.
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
    fn find_games(base: &Path, config: Option<&Config>) -> Result<Vec<Game>>;
}

/// Resolve the active save directory for an emulator: the environment
/// variable, then the config file, then the usual places on this system.
#[must_use]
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

/// Say why no save folder was found: what was tried, and how to point Pandora
/// at it. A path that was given but is not a valid install is called out, so
/// the user is not told that nothing exists when it does.
fn missing_location_message<E: Emulator>(config: Option<&Config>) -> String {
    let given = std::env::var(E::ENV_VAR)
        .ok()
        .map(PathBuf::from)
        .or_else(|| config.and_then(|c| E::config_path(&c.paths).cloned()));

    given.map_or_else(
        || {
            format!(
                "No {} save folder was found. Set {} or the path in the settings file to point Pandora at it...",
                E::NAME,
                E::ENV_VAR
            )
        },
        |path| {
            format!(
                "{} is not a {} install: {} does not contain its saves. \
                 Check the path, or set {} to the right folder...",
                path.display(),
                E::NAME,
                path.display(),
                E::ENV_VAR
            )
        },
    )
}

/// Whether a launcher's saves can be found on this machine, and why not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Presence {
    /// Its save folder was found and is valid.
    Found { location: PathBuf },
    /// A path was given (by the environment or the settings file), but it is
    /// not a valid install. The path is kept so it can be shown.
    Broken { given: PathBuf },
    /// There is no default location for this launcher, so it has to be set
    /// by the user before it can be found.
    NeedsSetup,
    /// Nothing was found at the default locations. Those are kept so they can
    /// be shown to the user.
    NotFound { checked: Vec<PathBuf> },
}

/// Work out whether an emulator's saves are on this machine.
pub fn probe<E: Emulator>(config: Option<&Config>) -> Presence {
    if let Some(location) = get_save_location::<E>(config) {
        return Presence::Found { location };
    }

    let given = std::env::var(E::ENV_VAR)
        .ok()
        .map(PathBuf::from)
        .or_else(|| config.and_then(|c| E::config_path(&c.paths).cloned()));
    if let Some(given) = given {
        return Presence::Broken { given };
    }

    let checked = E::candidate_paths();
    if checked.is_empty() {
        Presence::NeedsSetup
    } else {
        Presence::NotFound { checked }
    }
}

/// The games an emulator has saves for.
pub fn find_games<E: Emulator>(config: Option<&Config>) -> Result<Vec<Game>> {
    let base =
        get_save_location::<E>(config).with_context(|| missing_location_message::<E>(config))?;
    let mut games = E::find_games(&base, config)?;
    games.sort_by_key(|g| g.name.to_lowercase());
    Ok(games)
}

/// True when a path (or file name) ends with the given extension, ignoring case.
pub(crate) fn path_has_extension(path: &Path, ext: &str) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// True when a file name ends with the given extension, ignoring case.
pub(crate) fn name_has_extension(name: &str, ext: &str) -> bool {
    path_has_extension(Path::new(name), ext)
}

/// One entry per visible (non-dot) entry in a folder that `keep` accepts,
/// named by `name`. Entries that fail to read are an error.
pub(crate) fn named_entries(
    dir: &Path,
    keep: impl Fn(&std::fs::FileType) -> bool,
    name: impl Fn(&str) -> String,
) -> Result<Vec<Game>> {
    let mut games = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        let file_name = entry.file_name().to_string_lossy().to_string();
        if file_name.starts_with('.') || !keep(&entry.file_type()?) {
            continue;
        }
        games.push(Game::new(name(&file_name), entry.path()));
    }
    Ok(games)
}

/// The file name without its extension.
pub(crate) fn file_stem(name: &str) -> String {
    Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// One entry per regular file in a save folder.
pub(crate) fn flat_save_files(dir: &Path) -> Result<Vec<Game>> {
    named_entries(dir, std::fs::FileType::is_file, str::to_string)
}
