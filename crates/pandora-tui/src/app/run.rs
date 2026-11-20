//! The event loop: draw the screen, read a key, and act on it.

use super::{App, CrosstermBackend, Duration, Event, KeyCode, Result, Screen, Terminal, event, io};

impl App {
    pub fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
        let tick_rate = Duration::from_millis(100);

        loop {
            terminal.draw(|f| self.draw(f))?;

            self.check_job();

            if crossterm::event::poll(tick_rate)?
                && let Event::Key(key) = event::read()?
            {
                if self.show_popup {
                    // The popup has the key, so the shortcuts below do not apply.
                    self.handle_popup_input(key.code)?;
                } else if self.handle_search(key.code) {
                    // The key was used to look for a game.
                } else {
                    match self.screen {
                        Screen::Actions => self.handle_action_keys(key.code)?,
                        _ => self.handle_navigation(key.code)?,
                    }

                    if key.code == KeyCode::Char('q') {
                        self.save_where_we_were();
                        return Ok(());
                    }

                    if key.code == KeyCode::Char('t') {
                        self.cycle_theme();
                    }

                    if key.code == KeyCode::Char('r') {
                        self.refresh_dashboard();
                    }

                    if key.code == KeyCode::Char('u') {
                        self.undo_delete();
                    }

                    if key.code == KeyCode::Esc {
                        if self.screen == Screen::Games && !self.search.is_empty() {
                            self.search.clear();
                            self.filter_games();
                        } else if self.screen == Screen::Dashboard {
                            self.save_where_we_were();
                            return Ok(());
                        } else {
                            self.go_back();
                        }
                    }
                }
            }
        }
    }
}
