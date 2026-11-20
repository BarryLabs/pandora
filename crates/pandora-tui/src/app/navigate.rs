//! Moving around: screens, launchers, games, actions, and search.

use super::{App, KeyCode, Launcher, ListState, MessageType, PopupMode, Result, Screen, backup};

impl App {
    /// Switch to the next theme and save it to the config file.
    pub(crate) fn cycle_theme(&mut self) {
        self.config.ui.theme = self.config.ui.theme.next();
        let label = self.config.ui.theme.label();

        match self.config.save_theme_to_source(self.config.ui.theme) {
            Ok(()) => {
                self.message = Some(format!("Theme: {label}"));
                self.message_type = MessageType::Info;
            }
            Err(e) => {
                self.message = Some(format!("Theme: {label} (not saved: {e:#})"));
                self.message_type = MessageType::Error;
            }
        }
    }

    pub(crate) fn selected_launcher(&self) -> Option<Launcher> {
        self.launchers.get(self.selected_launcher).map(|l| l.0)
    }

    /// The game that is picked, if there is one.
    pub(crate) fn selected_game(&self) -> Option<&pandora_core::Game> {
        self.filtered
            .get(self.selected_game)
            .and_then(|index| self.games.get(*index))
    }

    pub(crate) fn load_games(&mut self) {
        let Some(launcher) = self.selected_launcher() else {
            return;
        };

        self.games = launcher.find_games(Some(&self.config)).unwrap_or_default();

        // Games that have backups but are not installed are added too, so
        // their saves can be put back.
        for (other, name) in backup::games_with_backups(&self.config).unwrap_or_default() {
            if other != launcher || self.games.iter().any(|g| g.name == name) {
                continue;
            }
            self.games.push(pandora_core::Game {
                name,
                save_path: std::path::PathBuf::new(),
                files: None,
            });
        }

        self.search.clear();
        self.searching = false;
        self.filter_games();
        self.selected_game = 0;
        self.game_state = ListState::default();
        self.game_state.select(Some(0));

        if self.games.is_empty() {
            self.set_message(
                format!("No games found for {launcher:?}..."),
                MessageType::Error,
            );
        }
    }

    /// Keep only the games that match the search.
    pub(crate) fn filter_games(&mut self) {
        let search = self.search.to_lowercase();

        self.filtered = self
            .games
            .iter()
            .enumerate()
            .filter(|(_, game)| search.is_empty() || game.name.to_lowercase().contains(&search))
            .map(|(index, _)| index)
            .collect();

        if self.selected_game >= self.filtered.len() {
            self.selected_game = self.filtered.len().saturating_sub(1);
        }
    }

    pub(crate) fn load_available_backups(&mut self) -> Result<()> {
        let Some(game) = self.selected_game() else {
            return Ok(());
        };
        let Some(launcher) = self.selected_launcher() else {
            return Ok(());
        };

        self.available_backups = backup::list_backups(&self.config, launcher, &game.name)?;
        self.selected_backup = 0;
        self.backup_state = ListState::default();
        self.backup_state.select(Some(0));
        Ok(())
    }

    pub(crate) fn close_popup(&mut self) {
        self.show_popup = false;
        self.popup_input.clear();
        self.popup_mode = PopupMode::None;
        self.current_action = None;
    }

    pub(crate) fn go_back(&mut self) {
        match self.screen {
            Screen::Dashboard => {}
            Screen::Launchers => self.screen = Screen::Dashboard,
            Screen::Games => {
                self.screen = Screen::Launchers;
                self.games.clear();
                self.filtered.clear();
                self.game_state = ListState::default();
            }
            Screen::Actions => self.screen = Screen::Games,
        }
        self.message = None;
    }

    pub(crate) const fn next(&mut self) {
        match self.screen {
            Screen::Dashboard => {
                let count = self.dashboard.items.len();
                if count > 0 {
                    self.dashboard_selected = (self.dashboard_selected + 1) % count;
                }
            }
            Screen::Launchers if !self.launchers.is_empty() => {
                self.selected_launcher = (self.selected_launcher + 1) % self.launchers.len();
            }
            Screen::Games if !self.filtered.is_empty() => {
                self.selected_game = (self.selected_game + 1) % self.filtered.len();
            }
            _ => {}
        }
    }

    pub(crate) const fn previous(&mut self) {
        match self.screen {
            Screen::Dashboard => {
                let count = self.dashboard.items.len();
                if count > 0 {
                    self.dashboard_selected = if self.dashboard_selected == 0 {
                        count - 1
                    } else {
                        self.dashboard_selected - 1
                    };
                }
            }
            Screen::Launchers if !self.launchers.is_empty() => {
                self.selected_launcher = if self.selected_launcher == 0 {
                    self.launchers.len() - 1
                } else {
                    self.selected_launcher - 1
                };
            }
            Screen::Games if !self.filtered.is_empty() => {
                self.selected_game = if self.selected_game == 0 {
                    self.filtered.len() - 1
                } else {
                    self.selected_game - 1
                };
            }
            _ => {}
        }
    }

    /// Handle typing on the games screen.
    ///
    /// Returns whether the key was used to look for a game, so it does not
    /// also act as a shortcut.
    pub(crate) fn handle_search(&mut self, key: KeyCode) -> bool {
        if self.screen != Screen::Games {
            return false;
        }

        match key {
            KeyCode::Char(c) if !c.is_control() => {
                self.search.push(c);
                self.searching = true;
                self.selected_game = 0;
                self.filter_games();
                true
            }
            KeyCode::Backspace => {
                self.search.pop();
                self.selected_game = 0;
                self.filter_games();
                true
            }
            _ => false,
        }
    }

    pub(crate) fn select(&mut self) {
        match self.screen {
            Screen::Dashboard => {
                // Go straight to the game that is picked, if there is one.
                match self.dashboard.items.get(self.dashboard_selected) {
                    Some(item) => {
                        let (launcher, game) = (item.launcher, item.game.clone());
                        self.jump_to(launcher, &game);
                    }
                    None => self.screen = Screen::Launchers,
                }
            }
            Screen::Launchers => {
                self.load_games();
                if !self.games.is_empty() {
                    self.screen = Screen::Games;
                    self.message = None;
                }
            }
            Screen::Games if !self.filtered.is_empty() => {
                self.screen = Screen::Actions;
            }
            _ => {}
        }
    }

    /// Go to a game, wherever it is.
    pub(crate) fn jump_to(&mut self, launcher: Launcher, game: &str) {
        let Some(index) = self
            .launchers
            .iter()
            .position(|(other, _)| *other == launcher)
        else {
            self.screen = Screen::Launchers;
            return;
        };

        self.selected_launcher = index;
        self.load_games();

        match self
            .filtered
            .iter()
            .position(|other| self.games.get(*other).is_some_and(|g| g.name == game))
        {
            Some(position) => {
                self.selected_game = position;
                self.game_state.select(Some(position));
                self.screen = Screen::Actions;
            }
            None => self.screen = Screen::Games,
        }

        self.message = None;
    }
}
