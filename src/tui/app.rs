use crate::cli::Launcher;
use crate::config::Config;
use crate::{backup, launchers};
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;
use std::time::Duration;

use super::state::{Action, MessageType, PopupMode, Screen};

pub struct App {
    pub(crate) config: Config,
    pub(crate) screen: Screen,
    pub(crate) launchers: Vec<(Launcher, String)>,
    pub(crate) selected_launcher: usize,
    pub(crate) games: Vec<crate::models::Game>,
    pub(crate) selected_game: usize,
    pub(crate) message: Option<String>,
    pub(crate) message_type: MessageType,
    pub(crate) show_popup: bool,
    pub(crate) popup_input: String,
    pub(crate) popup_mode: PopupMode,
    pub(crate) current_action: Option<Action>,
    pub(crate) selected_action: usize,
    pub(crate) available_backups: Vec<(String, bool)>,
    pub(crate) selected_backup: usize,
    pub(crate) pending_backup: Option<(String, bool)>,
}

impl App {
    pub fn new() -> Result<Self> {
        let config = Config::load()?;
        let candidates = vec![
            (Launcher::Cemu, "🎮 Cemu".to_string()),
            (Launcher::Citra, "👻 Citra".to_string()),
            (Launcher::Citron, "🎮 Citron".to_string()),
            (Launcher::Dolphin, "🐬 Dolphin".to_string()),
            (Launcher::Pcsx2, "🎮 PCSX2".to_string()),
            (Launcher::Shadps4, "🎮 ShadPS4".to_string()),
            (Launcher::Steam, "🚂 Steam".to_string()),
            (Launcher::Torzu, "🎮 Torzu".to_string()),
            (Launcher::Yuzu, "🎮 Yuzu".to_string()),
        ];

        let mut launchers = Vec::new();
        for (launcher, name) in candidates {
            let has_games = match launcher {
                Launcher::Cemu => launchers::cemu::find_cemu_games(Some(&config))
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Citra => launchers::citra::find_citra_games(Some(&config))
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Citron => launchers::citron::find_citron_games(Some(&config))
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Dolphin => launchers::dolphin::find_dolphin_games(Some(&config))
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Pcsx2 => launchers::pcsx2::find_pcsx2_games(Some(&config))
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Shadps4 => launchers::shadps4::find_shadps4_games(Some(&config))
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Steam => launchers::steam::find_steam_games()
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Torzu => launchers::torzu::find_torzu_games(Some(&config))
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Yuzu => launchers::yuzu::find_yuzu_games(Some(&config))
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
            };

            if has_games {
                launchers.push((launcher, name.to_string()));
            }
        }

        let (message, message_type) = if launchers.is_empty() {
            (
                Some(
                    "No save files detected for any launcher ✨\nInstall games or check paths..."
                        .to_string(),
                ),
                MessageType::Error,
            )
        } else {
            (None, MessageType::Info)
        };

        Ok(Self {
            config,
            screen: Screen::Launchers,
            launchers,
            selected_launcher: 0,
            games: vec![],
            selected_game: 0,
            message,
            message_type,
            show_popup: false,
            popup_input: String::new(),
            popup_mode: PopupMode::None,
            current_action: None,
            selected_action: 0,
            available_backups: vec![],
            selected_backup: 0,
            pending_backup: None,
        })
    }

    pub fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
        let tick_rate = Duration::from_millis(250);

        loop {
            terminal.draw(|f| self.draw(f))?;

            if crossterm::event::poll(tick_rate)? {
                match event::read()? {
                    Event::Key(key) => {
                        if self.show_popup {
                            if self.handle_popup_input(key.code)? {
                                continue;
                            }
                        } else {
                            match self.screen {
                                Screen::Actions => self.handle_action_keys(key.code)?,
                                _ => self.handle_navigation(key.code)?,
                            }

                            if key.code == KeyCode::Char('q') {
                                return Ok(());
                            }

                            if key.code == KeyCode::Esc {
                                if self.screen == Screen::Launchers {
                                    return Ok(());
                                } else {
                                    self.go_back();
                                }
                            }
                        }
                    }
                    Event::Resize(_, _) => continue,
                    _ => {}
                }
            }
        }
    }

    pub(crate) fn load_games(&mut self) -> Result<()> {
        let launcher = self.launchers[self.selected_launcher].0;
        self.games = match launcher {
            Launcher::Cemu => {
                launchers::cemu::find_cemu_games(Some(&self.config)).unwrap_or_default()
            }
            Launcher::Citra => {
                launchers::citra::find_citra_games(Some(&self.config)).unwrap_or_default()
            }
            Launcher::Citron => {
                launchers::citron::find_citron_games(Some(&self.config)).unwrap_or_default()
            }
            Launcher::Dolphin => {
                launchers::dolphin::find_dolphin_games(Some(&self.config)).unwrap_or_default()
            }
            Launcher::Pcsx2 => {
                launchers::pcsx2::find_pcsx2_games(Some(&self.config)).unwrap_or_default()
            }
            Launcher::Shadps4 => {
                launchers::shadps4::find_shadps4_games(Some(&self.config)).unwrap_or_default()
            }
            Launcher::Steam => launchers::steam::find_steam_games().unwrap_or_default(),
            Launcher::Torzu => {
                launchers::torzu::find_torzu_games(Some(&self.config)).unwrap_or_default()
            }
            Launcher::Yuzu => {
                launchers::yuzu::find_yuzu_games(Some(&self.config)).unwrap_or_default()
            }
        };
        self.selected_game = 0;

        if self.games.is_empty() {
            self.set_message(
                format!("No games found for {:?}...", launcher),
                MessageType::Error,
            );
        }
        Ok(())
    }

    pub(crate) fn load_available_backups(&mut self) -> Result<()> {
        if self.games.is_empty() {
            return Ok(());
        }
        let launcher = self.launchers[self.selected_launcher].0;
        let game_name = &self.games[self.selected_game].name;
        self.available_backups = backup::list_backups(&self.config, launcher, game_name)?;
        Ok(())
    }

    pub(crate) fn set_message(&mut self, msg: String, msg_type: MessageType) {
        self.message = Some(msg);
        self.message_type = msg_type;
    }

    pub(crate) fn show_result(&mut self, message: String, is_error: bool) {
        self.show_popup = true;
        self.popup_mode = PopupMode::Result { message, is_error };
    }

    pub(crate) fn close_popup(&mut self) {
        self.show_popup = false;
        self.popup_input.clear();
        self.popup_mode = PopupMode::None;
        self.current_action = None;
    }

    pub(crate) fn go_back(&mut self) {
        match self.screen {
            Screen::Games => {
                self.screen = Screen::Launchers;
                self.games.clear();
            }
            Screen::Actions => self.screen = Screen::Games,
            _ => {}
        }
        self.message = None;
    }

    pub(crate) fn next(&mut self) {
        match self.screen {
            Screen::Launchers => {
                self.selected_launcher = (self.selected_launcher + 1) % self.launchers.len();
            }
            Screen::Games if !self.games.is_empty() => {
                self.selected_game = (self.selected_game + 1) % self.games.len();
            }
            _ => {}
        }
    }

    pub(crate) fn previous(&mut self) {
        match self.screen {
            Screen::Launchers => {
                self.selected_launcher = if self.selected_launcher == 0 {
                    self.launchers.len() - 1
                } else {
                    self.selected_launcher - 1
                };
            }
            Screen::Games if !self.games.is_empty() => {
                self.selected_game = if self.selected_game == 0 {
                    self.games.len() - 1
                } else {
                    self.selected_game - 1
                };
            }
            _ => {}
        }
    }

    pub(crate) fn select(&mut self) -> Result<()> {
        match self.screen {
            Screen::Launchers => {
                self.load_games()?;
                if !self.games.is_empty() {
                    self.screen = Screen::Games;
                    self.message = None;
                }
            }
            Screen::Games => {
                if !self.games.is_empty() {
                    self.screen = Screen::Actions;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
