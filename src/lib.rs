//! Pandora — make your gamesaves portable.

use std::path::PathBuf;

pub mod backup;
pub mod cli;
pub mod config;
pub mod launchers;
pub mod titledb;
pub mod tui;

/// A discovered game/save target.
#[derive(Clone)]
pub struct Game {
    pub name: String,
    pub save_path: PathBuf,
}
