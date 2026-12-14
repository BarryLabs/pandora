//! The event loop: draw the screen, read a key, and act on it.
//!
//! When nothing is running, the loop blocks on `event::read()` instead of
//! polling, so an idle terminal interface uses no CPU at all. While a job is
//! running it polls briefly to advance the spinner.

use super::{App, CrosstermBackend, Duration, Event, KeyCode, Result, Screen, Terminal, event, io};

impl App {
    pub fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
        let tick_rate = Duration::from_millis(80);

        loop {
            let progressed = self.check_job();
            terminal.draw(|f| self.draw(f))?;

            let busy = self.job.is_some() || self.dashboard_job.is_some();
            let next = if busy && !progressed {
                if crossterm::event::poll(tick_rate)? {
                    Some(event::read()?)
                } else {
                    None
                }
            } else {
                Some(event::read()?)
            };

            if let Some(Event::Key(key)) = next
                && self.handle_key(key.code)?
            {
                self.save_where_we_were();
                return Ok(());
            }
        }
    }

    /// Handle one key press. Returns whether the user wants to quit.
    fn handle_key(&mut self, key: KeyCode) -> Result<bool> {
        if self.show_popup {
            // The popup has the key, so the shortcuts below do not apply.
            self.handle_popup_input(key)?;
            return Ok(false);
        }
        if self.handle_search(key) {
            return Ok(false);
        }

        match self.screen {
            Screen::Actions => self.handle_action_keys(key)?,
            _ => self.handle_navigation(key)?,
        }

        if !self.searching {
            if key == KeyCode::Char('q') {
                return Ok(true);
            }
            if key == KeyCode::Char('t') {
                self.cycle_theme();
            }
            if key == KeyCode::Char('r') {
                self.refresh_dashboard();
            }
            if key == KeyCode::Char('u') {
                self.undo_delete();
            }
        }

        if key == KeyCode::Esc {
            if self.screen == Screen::Games && !self.search.is_empty() {
                self.search.clear();
                self.searching = false;
                self.filter_games();
            } else if self.screen == Screen::Dashboard {
                return Ok(true);
            } else {
                self.go_back();
            }
        }

        Ok(false)
    }
}
