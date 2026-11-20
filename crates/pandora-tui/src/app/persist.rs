//! Remembering the settings and the place the user was in.

use super::{App, MessageType};

impl App {
    /// Go back to where the user was last time.
    pub(crate) fn remember_where_we_were(&mut self) {
        let Some(last) = self.config.ui.last_launcher.clone() else {
            return;
        };

        if let Some(index) = self
            .launchers
            .iter()
            .position(|(launcher, _)| launcher.to_string() == last)
        {
            self.selected_launcher = index;
        }
    }

    /// Remember where the user is, so it is there next time.
    pub(crate) fn save_where_we_were(&mut self) {
        let launcher = self.selected_launcher().map(|l| l.to_string());
        let game = self.selected_game().map(|g| g.name.clone());

        if self.config.ui.last_launcher == launcher && self.config.ui.last_game == game {
            return;
        }

        self.config.ui.last_launcher = launcher;
        self.config.ui.last_game = game;

        if let Err(e) = self.config.save_position_to_source(
            self.config.ui.last_launcher.clone(),
            self.config.ui.last_game.clone(),
        ) {
            self.set_message(format!("Could not remember: {e:#}"), MessageType::Error);
        }
    }
}
