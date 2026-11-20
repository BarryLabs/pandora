//! Building the app: loading the config, the launchers, and where the user was.

use super::{
    App, Config, Dashboard, LAUNCHER_EMOJI, ListState, MessageType, PopupMode, Presence, Result,
    Screen,
};

impl App {
    pub fn new() -> Result<Self> {
        let config = Config::load()?;
        Ok(Self::with_config(config))
    }

    /// Build the interface from a settings file that is already loaded.
    #[must_use]
    pub fn with_config(config: Config) -> Self {
        // The launchers that were found, using the same answer the command
        // line gives. A found launcher with no games is still listed, so it
        // does not look as though it had disappeared.
        let mut launchers = Vec::new();
        let mut broken = Vec::new();
        for &(launcher, emoji) in LAUNCHER_EMOJI {
            match launcher.presence(Some(&config)) {
                Presence::Found { .. } => {
                    let name = format!("{emoji} {}", launcher.label());
                    launchers.push((launcher, name));
                }
                Presence::Broken { .. } => broken.push(launcher.label()),
                Presence::NeedsSetup | Presence::NotFound { .. } => {}
            }
        }

        let (message, message_type) = if launchers.is_empty() {
            let text = if broken.is_empty() {
                "No save files detected for any launcher ✨\nInstall games, or run `pandora list --all`..."
                    .to_string()
            } else {
                format!(
                    "These launchers have a path set that is not a valid install: {}\nFix the path, or run `pandora list --all`...",
                    broken.join(", ")
                )
            };
            (Some(text), MessageType::Error)
        } else if !broken.is_empty() {
            (
                Some(format!(
                    "Not set up correctly: {} (run `pandora list --all`)",
                    broken.join(", ")
                )),
                MessageType::Error,
            )
        } else {
            (None, MessageType::Info)
        };

        let mut app = Self {
            config,
            screen: Screen::Dashboard,
            launchers,
            selected_launcher: 0,
            launcher_state: ListState::default(),
            games: vec![],
            filtered: vec![],
            selected_game: 0,
            game_state: ListState::default(),
            message,
            message_type,
            show_popup: false,
            popup_input: String::new(),
            popup_mode: PopupMode::None,
            current_action: None,
            selected_action: 0,
            available_backups: vec![],
            selected_backup: 0,
            backup_state: ListState::default(),
            pending_backup: None,
            search: String::new(),
            searching: false,
            job: None,
            trashed: None,
            dashboard: Dashboard::default(),
            dashboard_selected: 0,
        };

        app.remember_where_we_were();
        app.refresh_dashboard();
        app
    }
}
