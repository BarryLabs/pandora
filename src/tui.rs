use crate::cli::Launcher;
use crate::config::Config;
use crate::{backup, launchers};
use anyhow::Result;
use crossterm::{
    ExecutableCommand,
    event::{self, Event, KeyCode},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph},
};
use std::io;
use std::time::Duration;

mod theme {
    use ratatui::style::Color;
    pub const PINK: Color = Color::Rgb(255, 183, 178);
    pub const LAVENDER: Color = Color::Rgb(221, 198, 255);
    pub const MINT: Color = Color::Rgb(181, 234, 215);
    pub const CREAM: Color = Color::Rgb(255, 253, 208);
    pub const TEXT: Color = Color::Rgb(100, 100, 120);
    pub const HIGHLIGHT: Color = Color::Rgb(255, 158, 170);
    pub const ERROR: Color = Color::Rgb(255, 150, 150);
    pub const SUCCESS: Color = Color::Rgb(150, 255, 180);
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Launchers,
    Games,
    Actions,
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    BackupPlain,
    BackupEncrypted,
    RestoreLatest,
    RestoreDecrypt,
    RestoreSpecific,
}

pub struct App {
    config: Config,
    screen: Screen,
    launchers: Vec<(Launcher, String)>,
    selected_launcher: usize,
    games: Vec<crate::models::Game>,
    selected_game: usize,
    message: Option<String>,
    message_type: MessageType,
    show_popup: bool,
    popup_input: String,
    popup_mode: PopupMode,
    current_action: Option<Action>,
    selected_action: usize,
    available_backups: Vec<(String, bool)>,
    selected_backup: usize,
    pending_backup: Option<(String, bool)>,
}

#[derive(Clone, PartialEq)]
enum PopupMode {
    None,
    Encrypt,
    Decrypt,
    SelectBackup,
    Confirm { action: Action },
    Result { message: String, is_error: bool },
}

#[derive(Clone, Copy, PartialEq)]
enum MessageType {
    Info,
    Error,
}

impl App {
    fn new() -> Result<Self> {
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

        let (message, _msg_type) = if launchers.is_empty() {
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
            message_type: MessageType::Info,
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

    fn set_message(&mut self, msg: String, msg_type: MessageType) {
        self.message = Some(msg);
        self.message_type = msg_type;
    }

    fn load_games(&mut self) -> Result<()> {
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
                format!("No games found for {:?}", launcher),
                MessageType::Error,
            );
        }

        Ok(())
    }

    fn load_available_backups(&mut self) -> Result<()> {
        if self.games.is_empty() {
            return Ok(());
        }
        let launcher = self.launchers[self.selected_launcher].0;
        let game_name = &self.games[self.selected_game].name;
        self.available_backups = backup::list_backups(&self.config, launcher, game_name)?;
        Ok(())
    }

    fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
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
                    Event::Resize(_, _) => {
                        continue;
                    }
                    _ => {}
                }
            }
        }
    }

    fn show_result(&mut self, message: String, is_error: bool) {
        self.show_popup = true;
        self.popup_mode = PopupMode::Result { message, is_error };
    }

    fn handle_popup_input(&mut self, key: KeyCode) -> Result<bool> {
        if let PopupMode::Confirm { action } = &self.popup_mode {
            let action = *action;
            match key {
                KeyCode::Enter => {
                    self.close_popup();
                    self.execute_action(action)?;
                    return Ok(true);
                }
                KeyCode::Esc => {
                    self.close_popup();
                    return Ok(true);
                }
                _ => return Ok(true),
            }
        }
        match &self.popup_mode {
            PopupMode::Result { .. } => {
                if key == KeyCode::Enter || key == KeyCode::Esc {
                    self.close_popup();
                }
                Ok(true)
            }
            PopupMode::SelectBackup => {
                if self.available_backups.is_empty() {
                    self.close_popup();
                    return Ok(true);
                }
                match key {
                    KeyCode::Esc => self.close_popup(),
                    KeyCode::Down | KeyCode::Char('j') => {
                        if !self.available_backups.is_empty() {
                            self.selected_backup =
                                (self.selected_backup + 1) % self.available_backups.len();
                        }
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        if !self.available_backups.is_empty() {
                            self.selected_backup = if self.selected_backup == 0 {
                                self.available_backups.len() - 1
                            } else {
                                self.selected_backup - 1
                            };
                        }
                    }
                    KeyCode::Enter => {
                        let (backup_id, is_encrypted) =
                            self.available_backups[self.selected_backup].clone();
                        self.pending_backup = Some((backup_id, is_encrypted));

                        if is_encrypted {
                            self.popup_input.clear();
                            self.popup_mode = PopupMode::Decrypt;
                        } else {
                            self.execute_action(Action::RestoreSpecific)?;
                        }
                    }
                    _ => {}
                }
                Ok(true)
            }

            PopupMode::Encrypt | PopupMode::Decrypt => match key {
                KeyCode::Esc => {
                    self.close_popup();
                    self.pending_backup = None;
                    Ok(true)
                }
                KeyCode::Enter => {
                    if let Some(action) = self.current_action {
                        self.execute_action(action)?;
                    }
                    Ok(true)
                }
                KeyCode::Char(c) => {
                    self.popup_input.push(c);
                    Ok(true)
                }
                KeyCode::Backspace => {
                    self.popup_input.pop();
                    Ok(true)
                }
                _ => Ok(true),
            },

            PopupMode::None => Ok(true),

            _ => Ok(true),
        }
    }

    fn close_popup(&mut self) {
        self.show_popup = false;
        self.popup_input.clear();
        self.popup_mode = PopupMode::None;
        self.current_action = None;
    }

    fn handle_action_keys(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Char('1') => {
                self.selected_action = 0;
                self.trigger_action(0)?;
            }
            KeyCode::Char('2') => {
                self.selected_action = 1;
                self.trigger_action(1)?;
            }
            KeyCode::Char('3') => {
                self.selected_action = 2;
                self.trigger_action(2)?;
            }
            KeyCode::Char('4') => {
                self.selected_action = 3;
                self.trigger_action(3)?;
            }
            KeyCode::Char('5') => {
                self.selected_action = 4;
                self.trigger_action(4)?;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected_action = (self.selected_action + 1) % 5;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected_action = (self.selected_action + 4) % 5;
            }
            KeyCode::Enter => self.trigger_action(self.selected_action)?,
            KeyCode::Char('b') | KeyCode::Backspace => self.go_back(),
            _ => {}
        }
        Ok(())
    }

    fn trigger_action(&mut self, action_index: usize) -> Result<()> {
        match action_index {
            0 => self.initiate_action(Action::BackupPlain),
            1 => {
                self.popup_input.clear();
                self.show_popup = true;
                self.popup_mode = PopupMode::Encrypt;
                self.current_action = Some(Action::BackupEncrypted);
            }
            2 => self.initiate_action(Action::RestoreLatest),
            3 => {
                self.popup_input.clear();
                self.show_popup = true;
                self.popup_mode = PopupMode::Decrypt;
                self.current_action = Some(Action::RestoreDecrypt);
            }
            4 => {
                self.load_available_backups()?;
                if self.available_backups.is_empty() {
                    self.show_result("No backups found".to_string(), true);
                } else {
                    self.selected_backup = 0;
                    self.show_popup = true;
                    self.popup_mode = PopupMode::SelectBackup;
                    self.current_action = Some(Action::RestoreSpecific);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_navigation(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Down | KeyCode::Char('j') => self.next(),
            KeyCode::Up | KeyCode::Char('k') => self.previous(),
            KeyCode::Enter => self.select()?,
            _ => {}
        }
        Ok(())
    }

    fn initiate_action(&mut self, action: Action) {
        self.current_action = Some(action);
        match action {
            Action::RestoreLatest | Action::RestoreDecrypt | Action::RestoreSpecific => {
                self.show_popup = true;
                self.popup_mode = PopupMode::Confirm { action };
            }
            Action::BackupPlain | Action::BackupEncrypted => {
                let _ = self.execute_action(action);
            }
        }
    }

    fn execute_action(&mut self, action: Action) -> Result<()> {
        if self.games.is_empty() {
            self.show_result("No game selected".to_string(), true);
            return Ok(());
        }

        let launcher = self.launchers[self.selected_launcher].0;
        let game_name = self.games[self.selected_game].name.clone();

        match action {
            Action::BackupPlain => {
                match backup::backup(&self.config, launcher, &game_name, false, false, None) {
                    Ok(path) => {
                        let filename = path
                            .file_name()
                            .map(|n| n.to_string_lossy())
                            .unwrap_or_else(|| "unknown".into());
                        self.show_result(
                            format!(
                                "✓ Backup successful!\n\nSaved: {}\n\nPress Enter to close",
                                filename
                            ),
                            false,
                        );
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Backup failed:\n{}\n\nPress Enter to close", e),
                            true,
                        );
                    }
                }
            }
            Action::BackupEncrypted => {
                if self.popup_input.is_empty() {
                    self.show_result(
                        "Password cannot be empty\n\nPress Enter to close".to_string(),
                        true,
                    );
                    return Ok(());
                }
                match backup::backup(
                    &self.config,
                    launcher,
                    &game_name,
                    true,
                    false,
                    Some(&self.popup_input),
                ) {
                    Ok(path) => {
                        let filename = path
                            .file_name()
                            .map(|n| n.to_string_lossy())
                            .unwrap_or_else(|| "unknown".into());
                        self.show_result(
                            format!("🔒 Encrypted backup successful!\n\nSaved: {}\n\nPress Enter to close", filename),
                            false
                        );
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Encryption failed:\n{}\n\nPress Enter to close", e),
                            true,
                        );
                    }
                }
            }
            Action::RestoreLatest => {
                match backup::restore(&self.config, launcher, &game_name, None, false, None) {
                    Ok(_) => {
                        self.show_result("✓ Restore complete!\nYour save has been restored.\n\nPress Enter to close".to_string(), false);
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Restore failed:\n{}\n\nPress Enter to close", e),
                            true,
                        );
                    }
                }
            }
            Action::RestoreDecrypt => {
                if self.popup_input.is_empty() {
                    self.show_result(
                        "Password cannot be empty\n\nPress Enter to close".to_string(),
                        true,
                    );
                    return Ok(());
                }
                match backup::restore(
                    &self.config,
                    launcher,
                    &game_name,
                    None,
                    true,
                    Some(&self.popup_input),
                ) {
                    Ok(_) => {
                        self.show_result("✓ Restore complete!\nYour save has been restored.\n\nPress Enter to close".to_string(), false);
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Decryption failed:\n{}\n\nPress Enter to close", e),
                            true,
                        );
                    }
                }
            }
            Action::RestoreSpecific => {
                let (backup_id, needs_decrypt) = match self.pending_backup.take() {
                    Some(b) => b,
                    None => {
                        self.show_result("Error: No backup selected".to_string(), true);
                        return Ok(());
                    }
                };

                if needs_decrypt && self.popup_input.is_empty() {
                    self.show_result(
                        "Password cannot be empty\n\nPress Enter to close".to_string(),
                        true,
                    );
                    return Ok(());
                }

                let password = if needs_decrypt {
                    Some(self.popup_input.as_str())
                } else {
                    None
                };

                match backup::restore(
                    &self.config,
                    launcher,
                    &game_name,
                    Some(&backup_id),
                    needs_decrypt,
                    password,
                ) {
                    Ok(_) => {
                        let msg = if needs_decrypt {
                            format!(
                                "✓ Restored: {}\n(Decrypted and restored)\n\nPress Enter to close...",
                                backup_id
                            )
                        } else {
                            format!("✓ Restored: {}\n\nPress Enter to close", backup_id)
                        };
                        self.show_result(msg, false);
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Restore failed:\n{}\n\nPress Enter to close", e),
                            true,
                        );
                    }
                }
            }
        }
        Ok(())
    }

    fn go_back(&mut self) {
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

    fn next(&mut self) {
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

    fn previous(&mut self) {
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

    fn select(&mut self) -> Result<()> {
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

    fn draw(&self, frame: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(3),
            ])
            .split(frame.area());

        let header = Paragraph::new("Pandora")
            .style(
                Style::default()
                    .fg(theme::HIGHLIGHT)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Center);
        frame.render_widget(header, chunks[0]);

        match self.screen {
            Screen::Launchers => self.draw_launchers(frame, chunks[1]),
            Screen::Games => self.draw_games(frame, chunks[1]),
            Screen::Actions => self.draw_actions(frame, chunks[1]),
        }

        let footer_text = if let Some(ref msg) = self.message {
            msg.clone()
        } else {
            match self.screen {
                Screen::Launchers => "↑↓/jk: Navigate | Enter: Select | q: Quit".to_string(),
                Screen::Games => {
                    "↑↓/jk: Navigate | Enter: Actions | Esc: Back | q: Quit".to_string()
                }
                Screen::Actions => {
                    "1-5: Quick | ↑↓/jk: Navigate | Enter: Confirm | Esc/b: Back | q: Quit"
                        .to_string()
                }
            }
        };

        let footer_style = match self.message_type {
            MessageType::Error => Style::default().fg(theme::ERROR),
            _ => Style::default().fg(theme::TEXT),
        };

        let footer = Paragraph::new(footer_text)
            .style(footer_style)
            .alignment(Alignment::Center);
        frame.render_widget(footer, chunks[2]);

        if self.show_popup {
            self.draw_popup(frame);
        }
    }

    fn draw_launchers(&self, frame: &mut Frame, area: Rect) {
        if self.launchers.is_empty() {
            let msg = Paragraph::new("No launchers with saves detected!\n\nMake sure you have:\n• Games installed in standard locations\n• Played at least once (save directories created)\n• Proper emulator configurations")
                    .style(Style::default().fg(theme::TEXT))
                    .alignment(Alignment::Center);
            frame.render_widget(msg, area);
            return;
        }

        let items: Vec<ListItem> = self
            .launchers
            .iter()
            .map(|(_, name)| ListItem::new(name.as_str()))
            .collect();

        let mut state = ratatui::widgets::ListState::default();
        state.select(Some(self.selected_launcher));

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(format!(" Launchers ({}) ", self.launchers.len()))
                    .border_style(Style::default().fg(theme::LAVENDER)),
            )
            .highlight_style(
                Style::default()
                    .fg(theme::PINK)
                    .bg(theme::CREAM)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("❀ ");

        frame.render_stateful_widget(list, area, &mut state);
    }

    fn draw_games(&self, frame: &mut Frame, area: Rect) {
        if self.games.is_empty() {
            let msg = Paragraph::new("No games found! ✨\nPress Esc or q to go back.")
                .style(Style::default().fg(theme::TEXT))
                .alignment(Alignment::Center);
            frame.render_widget(msg, area);
            return;
        }
        let items: Vec<ListItem> = self
            .games
            .iter()
            .map(|g| ListItem::new(g.name.as_str()))
            .collect();

        let mut state = ratatui::widgets::ListState::default();
        state.select(Some(self.selected_game));

        let title = format!(" {} Games ", self.launchers[self.selected_launcher].1);
        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(title)
                    .border_style(Style::default().fg(theme::LAVENDER)),
            )
            .highlight_style(
                Style::default()
                    .fg(theme::MINT)
                    .bg(theme::CREAM)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("❀ ");

        frame.render_stateful_widget(list, area, &mut state);
    }

    fn draw_actions(&self, frame: &mut Frame, area: Rect) {
        let game_name = if self.games.is_empty() {
            "Unknown"
        } else {
            &self.games[self.selected_game].name
        };

        let actions = vec![
            ("💾", "Backup Plain", "1"),
            ("🔒", "Backup Encrypted", "2"),
            ("📂", "Restore Latest Plain Backup", "3"),
            ("🔓", "Restore Latest Encrypted Backup", "4"),
            ("📋", "Restore Specific Backup", "5"),
        ];

        let items: Vec<ListItem> = actions
            .iter()
            .enumerate()
            .map(|(i, (icon, desc, key))| {
                let style = if i == self.selected_action {
                    Style::default()
                        .fg(theme::CREAM)
                        .bg(theme::PINK)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme::TEXT)
                };

                let content = format!(" [{}] {} {} ", key, icon, desc);
                ListItem::new(content).style(style)
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(format!(" Actions ─ {} ", game_name))
                    .border_style(Style::default().fg(theme::LAVENDER)),
            )
            .highlight_symbol("❀ ");

        frame.render_widget(list, area);
    }

    fn draw_popup(&self, frame: &mut Frame) {
        let area = frame.area();
        let popup_area = Rect::new(area.width / 4, area.height / 2 - 5, area.width / 2, 10);

        frame.render_widget(Clear, popup_area);

        match &self.popup_mode {
            PopupMode::Result { message, is_error } => {
                let color = if *is_error {
                    theme::ERROR
                } else {
                    theme::SUCCESS
                };
                let title = if *is_error {
                    " ✗ Error "
                } else {
                    " ✓ Success "
                };

                let paragraph = Paragraph::new(message.as_str())
                    .style(Style::default().fg(color))
                    .alignment(Alignment::Center)
                    .wrap(ratatui::widgets::Wrap { trim: true })
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(title)
                            .border_style(Style::default().fg(color)),
                    );

                frame.render_widget(paragraph, popup_area);
            }
            PopupMode::Encrypt => {
                let content = format!(
                    "Enter encryption password:\n\n{}\n\nPress Enter to confirm",
                    "*".repeat(self.popup_input.len())
                );

                let popup = Paragraph::new(content)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(" 🔐 Encrypt ")
                            .border_style(Style::default().fg(theme::PINK)),
                    )
                    .alignment(Alignment::Center);

                frame.render_widget(popup, popup_area);
            }
            PopupMode::Decrypt => {
                let content = format!(
                    "Enter decryption password:\n\n{}\n\nPress Enter to confirm",
                    "*".repeat(self.popup_input.len())
                );

                let popup = Paragraph::new(content)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(" 🔓 Decrypt ")
                            .border_style(Style::default().fg(theme::PINK)),
                    )
                    .alignment(Alignment::Center);

                frame.render_widget(popup, popup_area);
            }
            PopupMode::SelectBackup => {
                let items: Vec<ListItem> = self
                    .available_backups
                    .iter()
                    .enumerate()
                    .map(|(i, (timestamp, is_encrypted))| {
                        let style = if i == self.selected_backup {
                            Style::default()
                                .fg(theme::PINK)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(theme::TEXT)
                        };

                        let icon = if *is_encrypted { "🔒" } else { "📄" };
                        let text = format!(" {} {} ", icon, timestamp);
                        ListItem::new(text).style(style)
                    })
                    .collect();

                let mut state = ratatui::widgets::ListState::default();
                state.select(Some(self.selected_backup));

                let list = List::new(items)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(" 📋 Select Backup (↑↓) ")
                            .border_style(Style::default().fg(theme::LAVENDER)),
                    )
                    .highlight_symbol("❀ ");

                let visible_items = (self.available_backups.len() as u16).min(8);
                let popup_height = visible_items + 4;

                let popup_area = Rect::new(
                    area.width / 4,
                    area.height.saturating_sub(popup_height) / 2,
                    area.width / 2,
                    popup_height,
                );

                frame.render_widget(Clear, popup_area);
                frame.render_stateful_widget(list, popup_area, &mut state);
            }
            PopupMode::Confirm { action } => {
                let action_desc = match action {
                    Action::RestoreLatest => "Restore Latest Backup",
                    Action::RestoreDecrypt => "Decrypt & Restore Latest",
                    Action::RestoreSpecific => "Restore Selected Backup",
                    _ => "Restore",
                };

                let game_name = if self.games.is_empty() {
                    "Unknown"
                } else {
                    &self.games[self.selected_game].name
                };

                let content = format!(
                    "⚠️  {}\n\nGame: {}\n\nThis will OVERWRITE your current save files!\n\nPress Enter to confirm or Esc to cancel.",
                    action_desc, game_name
                );

                let paragraph = Paragraph::new(content)
                    .style(Style::default().fg(theme::ERROR))
                    .alignment(Alignment::Center)
                    .wrap(ratatui::widgets::Wrap { trim: true })
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(" ⚠️ Confirm ")
                            .border_style(Style::default().fg(theme::ERROR)),
                    );

                frame.render_widget(paragraph, popup_area);
            }
            _ => {}
        }
    }
}

pub fn run_tui() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    stdout.execute(EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new()?;
    let res = app.run(&mut terminal);

    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;

    res
}
