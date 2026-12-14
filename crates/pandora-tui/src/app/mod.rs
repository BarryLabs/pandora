//! The terminal interface's state and what it does.
//!
//! The types are in `state`. The methods are grouped by what they do: `setup`
//! builds the app, `run` is the event loop, `navigate` moves around, `jobs`
//! runs background work, `messages` reports results, and `persist` remembers
//! where the user was.

mod jobs;
mod messages;
mod navigate;
mod persist;
mod run;
mod setup;
mod state;

pub use state::*;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode};
use pandora_core::backup;
use pandora_core::backup::BackupEntry;
use pandora_core::cli::Launcher;
use pandora_core::config::Config;
use pandora_core::launchers::Presence;
use ratatui::widgets::ListState;
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;
use std::sync::mpsc;
use std::time::Duration;
use zeroize::Zeroizing;

use super::state::{Action, MessageType, PopupMode, Screen};

pub struct App {
    pub(crate) config: Config,
    pub(crate) screen: Screen,
    pub(crate) launchers: Vec<(Launcher, String)>,
    pub(crate) selected_launcher: usize,
    pub(crate) launcher_state: ListState,
    pub(crate) games: Vec<pandora_core::Game>,
    /// The games that match the search, as places in `games`.
    pub(crate) filtered: Vec<usize>,
    /// The place in `filtered` that is picked.
    pub(crate) selected_game: usize,
    pub(crate) game_state: ListState,
    pub(crate) message: Option<String>,
    pub(crate) message_type: MessageType,
    pub(crate) show_popup: bool,
    /// The password being typed, wiped as soon as the popup closes.
    pub(crate) popup_input: Zeroizing<String>,
    pub(crate) popup_mode: PopupMode,
    pub(crate) current_action: Option<Action>,
    pub(crate) selected_action: usize,
    pub(crate) available_backups: Vec<BackupEntry>,
    pub(crate) selected_backup: usize,
    pub(crate) backup_state: ListState,
    pub(crate) pending_backup: Option<(String, bool)>,
    /// Whether the password prompt is for backing up a whole launcher.
    pub(crate) pending_backup_all: bool,
    /// What the user is typing to find a game.
    pub(crate) search: String,
    /// Whether the user is typing.
    pub(crate) searching: bool,
    /// The work that is going on.
    pub(crate) job: Option<Job>,
    /// A dashboard refresh, kept separate so it never interrupts a job.
    pub(crate) dashboard_job: Option<Job>,
    /// The backup that was deleted and can be put back.
    pub(crate) trashed: Option<Trashed>,
    /// The numbers on the dashboard.
    pub(crate) dashboard: Dashboard,
    /// The game on the dashboard that is picked.
    pub(crate) dashboard_selected: usize,
}
