//! Shared backup status for user interfaces.

use super::verify::save_stats;
use super::{BackupEntry, is_outdated_at, list_backups};
use crate::Game;
use crate::cli::Launcher;
use crate::config::Config;
use anyhow::Result;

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
    // The backups are listed once, and the saves are walked once, so both the
    // numbers and the state come from the same look at the disk.
    let backups = list_backups(config, launcher, &game.name).unwrap_or_default();
    let saves = save_stats(&game);
    let state = if backups.is_empty() {
        State::Missing
    } else if is_outdated_at(saves.newest, &backups) {
        State::Changed
    } else {
        State::Good
    };

    GameStatus {
        launcher,
        game,
        state,
        save_files: saves.files,
        save_bytes: saves.bytes,
        last_backup: backups.into_iter().next(),
    }
}
