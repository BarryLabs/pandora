use crate::backup;
use crate::backup::BackupEntry;
use crate::cli::Launcher;
use crate::config::Config;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::widgets::ListState;
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;
use std::time::Duration;

use super::state::{Action, MessageType, PopupMode, Screen};

const LAUNCHER_CANDIDATES: &[(Launcher, &str)] = &[
    (Launcher::Ares, "🦋 ares"),
    (Launcher::Azahar, "🌸 Azahar"),
    (Launcher::Cemu, "☕ Cemu"),
    (Launcher::Citra, "👻 Citra"),
    (Launcher::Citron, "🍋 Citron"),
    (Launcher::Dolphin, "🐬 Dolphin"),
    (Launcher::Duckstation, "🦆 Duckstation"),
    (Launcher::Flycast, "🌀 Flycast"),
    (Launcher::Lutris, "🍷 Lutris"),
    (Launcher::Mame, "🏛️ MAME"),
    (Launcher::Mednafen, "🧪 Mednafen"),
    (Launcher::MelonDS, "🍉 MelonDS"),
    (Launcher::Mesen, "🧭 Mesen"),
    (Launcher::Mgba, "🕹️ mGBA"),
    (Launcher::Mupen64Plus, "🔺 Mupen64Plus"),
    (Launcher::Nestopia, "🪾 Nestopia"),
    (Launcher::Pcsx2, "📀 PCSX2"),
    (Launcher::Ppsspp, "📱 PPSSPP"),
    (Launcher::RetroArch, "🎛️ RetroArch"),
    (Launcher::Rpcs3, "🎮 RPCS3"),
    (Launcher::SameBoy, "🟩 SameBoy"),
    (Launcher::ScummVm, "🤠 ScummVM"),
    (Launcher::Shadps4, "🎬 ShadPS4"),
    (Launcher::Steam, "🚂 Steam"),
    (Launcher::Torzu, "🐟 Torzu"),
    (Launcher::Vita3k, "⚡ Vita3K"),
    (Launcher::Xemu, "❎ Xemu"),
    (Launcher::Xenia, "🟩 Xenia"),
    (Launcher::Yuzu, "🍊 Yuzu"),
];

pub struct App {
    pub(crate) config: Config,
    pub(crate) screen: Screen,
    pub(crate) launchers: Vec<(Launcher, String)>,
    pub(crate) selected_launcher: usize,
    pub(crate) launcher_state: ListState,
    pub(crate) games: Vec<crate::Game>,
    pub(crate) selected_game: usize,
    pub(crate) game_state: ListState,
    pub(crate) message: Option<String>,
    pub(crate) message_type: MessageType,
    pub(crate) show_popup: bool,
    pub(crate) popup_input: String,
    pub(crate) popup_mode: PopupMode,
    pub(crate) current_action: Option<Action>,
    pub(crate) selected_action: usize,
    pub(crate) available_backups: Vec<BackupEntry>,
    pub(crate) selected_backup: usize,
    pub(crate) backup_state: ListState,
    pub(crate) pending_backup: Option<(String, bool)>,
}

impl App {
    pub fn new() -> Result<Self> {
        let config = Config::load()?;

        let mut launchers = Vec::new();
        for &(launcher, name) in LAUNCHER_CANDIDATES {
            if launcher
                .find_games(Some(&config))
                .map(|g| !g.is_empty())
                .unwrap_or(false)
            {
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
            launcher_state: ListState::default(),
            games: vec![],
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

                            if key.code == KeyCode::Char('t') {
                                self.cycle_theme();
                            }

                            if key.code == KeyCode::Esc {
                                if self.screen == Screen::Launchers {
                                    return Ok(());
                                }
                                self.go_back();
                            }
                        }
                    }
                    Event::Resize(_, _) => continue,
                    _ => {}
                }
            }
        }
    }

    /// Switch to the next theme, save it to the config file, and confirm.
    ///
    /// A save failure is shown as an error, and the new theme still applies for
    /// this session.
    pub(crate) fn cycle_theme(&mut self) {
        self.config.ui.theme = self.config.ui.theme.next();
        let label = self.config.ui.theme.label();

        match Config::save_theme(self.config.ui.theme) {
            Ok(()) => {
                self.message = Some(format!("Theme: {}", label));
                self.message_type = MessageType::Info;
            }
            Err(e) => {
                self.message = Some(format!("Theme: {} (not saved: {:#})", label, e));
                self.message_type = MessageType::Error;
            }
        }
    }

    pub(crate) fn selected_launcher(&self) -> Option<Launcher> {
        self.launchers.get(self.selected_launcher).map(|l| l.0)
    }

    pub(crate) fn selected_game(&self) -> Option<&crate::Game> {
        self.games.get(self.selected_game)
    }

    pub(crate) fn load_games(&mut self) -> Result<()> {
        let Some(launcher) = self.selected_launcher() else {
            return Ok(());
        };

        self.games = launcher.find_games(Some(&self.config)).unwrap_or_default();
        self.selected_game = 0;
        self.game_state = ListState::default();
        self.game_state.select(Some(0));

        if self.games.is_empty() {
            self.set_message(
                format!("No games found for {:?}...", launcher),
                MessageType::Error,
            );
        }
        Ok(())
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
                self.game_state = ListState::default();
            }
            Screen::Actions => self.screen = Screen::Games,
            _ => {}
        }
        self.message = None;
    }

    pub(crate) fn next(&mut self) {
        match self.screen {
            Screen::Launchers if !self.launchers.is_empty() => {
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
            Screen::Launchers if !self.launchers.is_empty() => {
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
            Screen::Games if !self.games.is_empty() => {
                self.screen = Screen::Actions;
            }
            _ => {}
        }
        Ok(())
    }
}
