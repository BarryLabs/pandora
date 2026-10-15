//! Pandora — make your gamesaves portable.

use std::path::PathBuf;

pub mod backup;
pub mod cli;
pub mod config;
pub mod gametdb;
pub mod launchers;
pub mod titledb;
pub mod tui;

/// A discovered game/save target.
#[derive(Clone)]
pub struct Game {
    pub name: String,
    pub save_path: PathBuf,
    /// When set, the entry is only these files directly inside `save_path`
    /// (for example one game's saves on a shared memory card). Backup takes only
    /// these files, and restore writes only these files back, leaving the rest of
    /// the folder alone. When `None`, the whole `save_path` is the entry.
    pub files: Option<Vec<String>>,
}
