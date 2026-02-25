use crate::cli::Launcher;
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
    text::{Line, Span},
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
}

pub struct App {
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
}

#[derive(Clone, PartialEq)]
enum PopupMode {
    None,
    Encrypt,
    Decrypt,
    Result { message: String, is_error: bool },
}

#[derive(Clone, Copy, PartialEq)]
enum MessageType {
    Info,
    Success,
    Error,
}

impl App {
    fn new() -> Result<Self> {
        let candidates = vec![
            (Launcher::Citra, "👻 Citra".to_string()),
            (Launcher::Dolphin, "🐬 Dolphin".to_string()),
            (Launcher::Pcsx2, "🎮 PCSX2".to_string()),
            (Launcher::Steam, "🚂 Steam".to_string()),
            (Launcher::Torzu, "🍃 Torzu".to_string()),
            (Launcher::Yuzu, "🍋 Yuzu".to_string()),
        ];

        let mut launchers = Vec::new();
        for (launcher, name) in candidates {
            let has_games = match launcher {
                Launcher::Citra => launchers::citra::find_citra_games()
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Dolphin => launchers::dolphin::find_dolphin_games()
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Pcsx2 => launchers::pcsx2::find_pcsx2_games()
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Steam => launchers::steam::find_steam_games()
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Torzu => launchers::torzu::find_torzu_games()
                    .map(|g| !g.is_empty())
                    .unwrap_or(false),
                Launcher::Yuzu => launchers::yuzu::find_yuzu_games()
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
                    "No save files detected for any launcher ✨\nInstall games or check paths."
                        .to_string(),
                ),
                MessageType::Error,
            )
        } else {
            (None, MessageType::Info)
        };

        Ok(Self {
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
        })
    }

    fn set_message(&mut self, msg: String, msg_type: MessageType) {
        self.message = Some(msg);
        self.message_type = msg_type;
    }

    fn load_games(&mut self) -> Result<()> {
        let launcher = self.launchers[self.selected_launcher].0;
        self.games = match launcher {
            Launcher::Citra => launchers::citra::find_citra_games().unwrap_or_default(),
            Launcher::Dolphin => launchers::dolphin::find_dolphin_games().unwrap_or_default(),
            Launcher::Pcsx2 => launchers::pcsx2::find_pcsx2_games().unwrap_or_default(),
            Launcher::Steam => launchers::steam::find_steam_games().unwrap_or_default(),
            Launcher::Torzu => launchers::torzu::find_torzu_games().unwrap_or_default(),
            Launcher::Yuzu => launchers::yuzu::find_yuzu_games().unwrap_or_default(),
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

    fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
        let tick_rate = Duration::from_millis(250);

        loop {
            terminal.draw(|f| self.draw(f))?;

            if crossterm::event::poll(tick_rate)? {
                if let Event::Key(key) = event::read()? {
                    if self.show_popup {
                        if self.handle_popup_input(key.code)? {
                            continue;
                        }
                    } else {
                        match self.screen {
                            Screen::Actions => self.handle_action_keys(key.code)?,
                            _ => self.handle_navigation(key.code)?,
                        }

                        if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                            if self.screen == Screen::Launchers {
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

    fn show_result(&mut self, message: String, is_error: bool) {
        self.show_popup = true;
        self.popup_mode = PopupMode::Result { message, is_error };
    }

    fn handle_popup_input(&mut self, key: KeyCode) -> Result<bool> {
        match &self.popup_mode {
            PopupMode::Result { .. } => {
                if key == KeyCode::Enter || key == KeyCode::Esc {
                    self.close_popup();
                }
                Ok(true)
            }
            PopupMode::Encrypt | PopupMode::Decrypt => match key {
                KeyCode::Esc => {
                    self.close_popup();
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
            KeyCode::Char('1') => self.initiate_action(Action::BackupPlain),
            KeyCode::Char('2') => {
                self.popup_input.clear();
                self.show_popup = true;
                self.popup_mode = PopupMode::Encrypt;
                self.current_action = Some(Action::BackupEncrypted);
            }
            KeyCode::Char('3') => self.initiate_action(Action::RestoreLatest),
            KeyCode::Char('4') => {
                self.popup_input.clear();
                self.show_popup = true;
                self.popup_mode = PopupMode::Decrypt;
                self.current_action = Some(Action::RestoreDecrypt);
            }
            KeyCode::Char('b') | KeyCode::Backspace => self.go_back(),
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
            Action::BackupPlain | Action::RestoreLatest => {
                let _ = self.execute_action(action);
            }
            _ => {}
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
            Action::BackupPlain => match backup::backup(launcher, &game_name, false, false, None) {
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
            },
            Action::BackupEncrypted => {
                if self.popup_input.is_empty() {
                    self.show_result(
                        "Password cannot be empty\n\nPress Enter to close".to_string(),
                        true,
                    );
                    return Ok(());
                }
                match backup::backup(launcher, &game_name, true, false, Some(&self.popup_input)) {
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
                match backup::restore(launcher, &game_name, None, false, None) {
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
                match backup::restore(launcher, &game_name, None, true, Some(&self.popup_input)) {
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
            Screen::Actions => {
                // Actions selected via number keys, Enter does nothing or repeats last action
            }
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

        let header = Paragraph::new("✿ Pandora ✿")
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
                Screen::Actions => "1-4: Actions | b: Back | q: Quit".to_string(),
            }
        };

        let footer_style = match self.message_type {
            MessageType::Error => Style::default().fg(theme::ERROR),
            MessageType::Success => Style::default().fg(theme::SUCCESS),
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
            .enumerate()
            .map(|(i, (_, name))| {
                let style = if i == self.selected_launcher {
                    Style::default()
                        .fg(theme::PINK)
                        .add_modifier(Modifier::BOLD)
                        .bg(theme::CREAM)
                } else {
                    Style::default().fg(theme::TEXT)
                };
                ListItem::new(name.as_str()).style(style)
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(format!("Launchers Found: {}", self.launchers.len()))
                    .border_style(Style::default().fg(theme::LAVENDER)),
            )
            .highlight_symbol("❀ ");

        frame.render_widget(list, area);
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
            .enumerate()
            .map(|(i, game)| {
                let style = if i == self.selected_game {
                    Style::default()
                        .fg(theme::MINT)
                        .add_modifier(Modifier::BOLD)
                        .bg(theme::CREAM)
                } else {
                    Style::default().fg(theme::TEXT)
                };
                ListItem::new(game.name.as_str()).style(style)
            })
            .collect();

        let title = format!(" Games ({}) ", self.launchers[self.selected_launcher].1);
        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(title)
                    .border_style(Style::default().fg(theme::LAVENDER)),
            )
            .highlight_symbol("♡ ");

        frame.render_widget(list, area);
    }

    fn draw_actions(&self, frame: &mut Frame, area: Rect) {
        let game_name = if self.games.is_empty() {
            "Unknown"
        } else {
            &self.games[self.selected_game].name
        };

        let text = vec![
            Line::from(vec![
                Span::raw("Selected: "),
                Span::styled(
                    game_name,
                    Style::default()
                        .fg(theme::PINK)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "1",
                    Style::default()
                        .fg(theme::HIGHLIGHT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(". 💾 Backup Plain           "),
                Span::styled(
                    "2",
                    Style::default()
                        .fg(theme::HIGHLIGHT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(". 🔒 Backup Encrypted"),
            ]),
            Line::from(vec![
                Span::styled(
                    "3",
                    Style::default()
                        .fg(theme::HIGHLIGHT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(". 📂 Restore Latest plain      "),
                Span::styled(
                    "4",
                    Style::default()
                        .fg(theme::HIGHLIGHT)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(". 🔓 Restore Latest Encrypted"),
            ]),
        ];

        let paragraph = Paragraph::new(text)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(" Actions ")
                    .border_style(Style::default().fg(theme::LAVENDER)),
            )
            .alignment(Alignment::Center);

        frame.render_widget(paragraph, area);
    }

    fn draw_popup(&self, frame: &mut Frame) {
        let area = frame.size();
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
