//! The graphical interface.
//!
//! The app keeps its state in one place and draws it in another, so the
//! interface can be changed without touching the logic.
//!
//! ## Not stealing resources
//!
//! The window sleeps when nothing is happening. A frame is only asked for
//! when the user does something, or when an animation is on the move. That is
//! what keeps the app from taking a bite out of the battery.
//!
//! Work that takes a while, like looking for saves, happens on another thread
//! and comes back through a channel. Only one such job runs at a time, so a
//! double click cannot start two backups of the same game.
//!
//! ## Passwords
//!
//! A password is held in memory only while the action that needs it runs. It
//! is wiped as soon as it is no longer needed, and it is never written to the
//! config file or shown back to the user.

mod actions;
#[cfg(test)]
mod batch_tests;
mod draw;
mod jobs;
mod scan;
mod state;
#[cfg(test)]
mod tests;

pub use state::*;

use crate::anim::{Anim, Animations, Ease};
use crate::layout::Shape;
use crate::row::{Row, Status};
use crate::settings::Settings;
use crate::theme::Palette;
use egui::{RichText, Stroke, Visuals};
use pandora_core::config::Config;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// The graphical interface.
pub struct App {
    /// The settings.
    pub config: Config,
    /// The colors.
    pub palette: Palette,
    /// The shape of the interface.
    pub shape: Shape,
    /// The animations that are running.
    pub animations: Animations,
    /// The work that is going on.
    pub job: Option<Job>,
    /// What the last scan found.
    pub summary: Summary,
    /// The games, as the interface sees them.
    pub rows: Vec<Row>,
    /// The games that match the search.
    pub filtered: Vec<usize>,
    /// The game that is picked.
    pub selected: usize,
    /// What the user is typing.
    pub search: String,
    /// Something worth saying.
    pub message: Option<String>,
    /// The settings window.
    pub settings: Settings,
    /// The pulse that shows the app is alive.
    pulse: Anim,
    /// The eased width of the coverage bar.
    pub(crate) coverage: Anim,
    /// The palette whose visuals have been handed to egui.
    applied_palette: Option<Palette>,
    /// A password-gated operation waiting for the user.
    pub action: Option<PendingAction>,
    /// The password typed for the pending operation. Wiped once it is used.
    pub password: Zeroizing<String>,
    /// Whether the password box should take the keyboard focus. Only the
    /// frame the prompt opens on, so it does not take focus back from anything
    /// the user clicks afterwards.
    focus_password: bool,
}

impl App {
    /// Build the app and start looking for saves.
    #[must_use]
    pub fn new(config: Config) -> Self {
        let mut app = Self::build(config);
        app.start_scan();
        app
    }

    /// Build the app, without looking for saves yet.
    #[must_use]
    pub fn build(config: Config) -> Self {
        let palette = Palette::of(config.ui.theme);

        Self {
            config,
            palette,
            shape: Shape::default(),
            animations: Animations::new(),
            job: None,
            summary: Summary::default(),
            rows: Vec::new(),
            filtered: Vec::new(),
            selected: 0,
            search: String::new(),
            message: None,
            settings: Settings::default(),
            action: None,
            password: Zeroizing::new(String::new()),
            focus_password: false,
            pulse: Anim::new(0.0)
                .with_duration(Duration::from_millis(1600))
                .with_ease(Ease::InOut),
            coverage: Anim::new(0.0)
                .with_duration(Duration::from_millis(420))
                .with_ease(Ease::Out),
            applied_palette: None,
        }
    }
}
