//! Shared backup status for user interfaces.

use super::{BackupEntry, is_outdated, list_backups};
use crate::Game;
use crate::cli::Launcher;
use crate::config::Config;
use anyhow::Result;
use std::fs;
use std::path::Path;

/// How well a game's saves are protected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// There is no backup.
    Missing,
    /// The saves changed after the newest backup.
    Changed,
    /// The newest backup is current.
    Good,
}

/// The backup state of one discovered game.
#[derive(Debug, Clone)]
pub struct GameStatus {
    pub launcher: Launcher,
    pub game: Game,
    pub state: State,
    pub save_files: usize,
    pub save_bytes: u64,
    pub last_backup: Option<BackupEntry>,
}

/// Find every installed game and work out its backup status.
pub fn discover(config: &Config) -> Result<Vec<GameStatus>> {
    let mut result = Vec::new();
    for launcher in crate::cli::all_launchers() {
        let Ok(games) = launcher.find_games(Some(config)) else {
            continue;
        };
        for game in games {
            result.push(status_for(config, launcher, game));
        }
    }
    Ok(result)
}

/// Work out the backup state of one game.
#[must_use]
pub fn status_for(config: &Config, launcher: Launcher, game: Game) -> GameStatus {
    let backups = list_backups(config, launcher, &game.name).unwrap_or_default();
    let (save_files, save_bytes) = save_size(&game);
    let state = if backups.is_empty() {
        State::Missing
    } else if is_outdated(config, launcher, &game).unwrap_or(true) {
        State::Changed
    } else {
        State::Good
    };

    GameStatus {
        launcher,
        game,
        state,
        save_files,
        save_bytes,
        last_backup: backups.into_iter().next(),
    }
}

/// Count the save files and their total size.
fn save_size(game: &Game) -> (usize, u64) {
    let mut files = 0;
    let mut bytes = 0;
    if let Some(names) = &game.files {
        for name in names {
            if let Ok(metadata) = fs::metadata(game.save_path.join(name))
                && metadata.is_file()
            {
                files += 1;
                bytes += metadata.len();
            }
        }
    } else if game.save_path.is_file() {
        files = 1;
        bytes = game.save_path.metadata().map_or(0, |m| m.len());
    } else {
        count_tree(&game.save_path, &mut files, &mut bytes);
    }
    (files, bytes)
}

fn count_tree(path: &Path, files: &mut usize, bytes: &mut u64) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_file() {
            *files += 1;
            *bytes += metadata.len();
        } else if metadata.is_dir() {
            count_tree(&entry.path(), files, bytes);
        }
    }
}
