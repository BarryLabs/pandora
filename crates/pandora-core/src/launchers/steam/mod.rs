//! Steam: finding the save folders, the libraries, and the names of installed games.
//!
//! The launcher itself is in `emulator`. Finding the libraries is in `library`,
//! finding save folders is in `saves`, and reading installed game names is in
//! `names`.

mod emulator;
mod library;
mod names;
mod saves;

pub use emulator::Steam;
pub use saves::{find_common_directories, find_steam_save_folders};

use crate::Game;
use crate::cli::Launcher;
use crate::config::{Config, EmulatorPaths, SteamMode};
use crate::launchers::Emulator;
use crate::titledb::{self, TitleDb};
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
