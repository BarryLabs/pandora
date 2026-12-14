//! The engine behind Pandora: finding saves, backing them up, and restoring
//! them. No user interface, so any interface can be built on top.

use std::path::PathBuf;

pub mod backup;
pub mod cli;
pub mod config;
pub mod error;
pub mod file;
pub mod format;
pub mod gametdb;
pub mod launchers;
pub mod process;
pub mod storage;
pub mod theme;
pub mod titledb;

/// A discovered game/save target.
#[derive(Clone, Debug)]
pub struct Game {
    pub name: String,
    pub save_path: PathBuf,
    /// When set, only these files inside `save_path` belong to this game.
    /// This is how one game's saves on a shared memory card are handled.
    pub files: Option<Vec<String>>,
}

impl Game {
    /// A game whose saves are the whole `save_path`.
    #[must_use]
    pub fn new(name: impl Into<String>, save_path: impl Into<PathBuf>) -> Self {
        Self {
            name: name.into(),
            save_path: save_path.into(),
            files: None,
        }
    }
}
