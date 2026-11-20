//! The interactive terminal user interface for Pandora, built with ratatui.
//!
//! This crate can be used in two ways:
//!
//! - as the `pandora-tui` binary, which starts the interface right away,
//! - as a library, so other programs can start it.

pub mod app;
pub mod handlers;
pub mod state;
pub mod theme;
pub mod ui;

#[cfg(test)]
mod tests;

pub use app::App;
pub use state::*;

use anyhow::Result;
use crossterm::{
    ExecutableCommand,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io::{self, stdout};

/// Puts the terminal back the way it was, even if something goes wrong.
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = io::stdout().execute(LeaveAlternateScreen);
    }
}

pub fn run_tui() -> Result<()> {
    let config = pandora_core::config::Config::load()?;
    run_tui_with_config(config)
}

/// Start the interface with settings that are already loaded.
pub fn run_tui_with_config(config: pandora_core::config::Config) -> Result<()> {
    enable_raw_mode()?;
    let _guard = TerminalGuard;

    let mut stdout = stdout();
    stdout.execute(EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::with_config(config);
    app.run(&mut terminal)
}
