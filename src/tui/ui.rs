use crate::tui::app::App;
use crate::tui::state::{Action, PopupMode, Screen};
use crate::tui::theme;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Padding, Paragraph},
};

impl App {
    pub fn draw(&mut self, frame: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(3),
            ])
            .split(frame.area());

        let header = Paragraph::new("Pandora's Box")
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
                    "1-3: Quick | ↑↓/jk: Navigate | Enter: Confirm | Esc/b: Back | q: Quit"
                        .to_string()
                }
            }
        };

        let footer_style = match self.message_type {
            crate::tui::state::MessageType::Error => Style::default().fg(theme::ERROR),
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

    fn draw_launchers(&mut self, frame: &mut Frame, area: Rect) {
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

        self.launcher_state.select(Some(self.selected_launcher));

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
            .highlight_symbol("✦ ");

        frame.render_stateful_widget(list, area, &mut self.launcher_state);
    }

    fn draw_games(&mut self, frame: &mut Frame, area: Rect) {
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

        self.game_state.select(Some(self.selected_game));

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
            .highlight_symbol("✦ ");

        frame.render_stateful_widget(list, area, &mut self.game_state);
    }

    fn draw_actions(&self, frame: &mut Frame, area: Rect) {
        let game_name = if self.games.is_empty() {
            "Unknown"
        } else {
            &self.games[self.selected_game].name
        };

        let actions = [
            ("💾", "Backup", "1"),
            ("📂", "Restore Latest", "2"),
            ("📋", "Browse Backups", "3"),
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
                ListItem::new(format!(" [{}] {} {} ", key, icon, desc)).style(style)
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
            .highlight_symbol("✦ ");

        frame.render_widget(list, area);
    }

    fn draw_popup(&mut self, frame: &mut Frame) {
        match &self.popup_mode {
            PopupMode::Encrypt | PopupMode::Decrypt => {
                let encrypting = matches!(self.popup_mode, PopupMode::Encrypt);
                let title = if encrypting {
                    " 🔐 Encrypt "
                } else {
                    " 🔓 Decrypt "
                };
                let label = if encrypting {
                    "Enter a strong password to protect this backup."
                } else {
                    "Enter the password used to encrypt this backup."
                };
                let password = self.popup_input.chars().map(|_| '●').collect::<String>();
                let placeholder = if password.is_empty() {
                    "Type password…"
                } else {
                    password.as_str()
                };
                let hint = "[Enter] Confirm   [Esc] Cancel";

                let body = Text::from(vec![
                    Line::from(Span::styled(label, Style::default().fg(theme::TEXT))),
                    Line::raw(""),
                    Line::from(Span::styled(
                        placeholder,
                        Style::default()
                            .fg(theme::PINK)
                            .add_modifier(Modifier::BOLD),
                    )),
                    Line::raw(""),
                    Line::from(Span::styled(hint, Style::default().fg(theme::LAVENDER))),
                ]);

                let popup_area = centered_fixed_rect(60, 12, frame.area());
                self.render_popup_window(frame, popup_area, title, body, theme::PINK);
            }
            PopupMode::ConfirmEncrypt => {
                let title = " 🔐 Encrypt Backup? ";
                let body = Text::from(vec![
                    Line::from(Span::styled(
                        "Would you like to password-protect this backup?",
                        Style::default().fg(theme::TEXT),
                    )),
                    Line::raw(""),
                    Line::from(vec![
                        Span::styled(
                            "[y]",
                            Style::default()
                                .fg(theme::SUCCESS)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" Yes, encrypt "),
                        Span::styled(
                            "   [n/Enter]",
                            Style::default()
                                .fg(theme::LAVENDER)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" No, skip encryption "),
                    ]),
                    Line::from(vec![
                        Span::styled(
                            "[Esc]",
                            Style::default()
                                .fg(theme::ERROR)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" Cancel"),
                    ]),
                ]);
                let popup_area = centered_fixed_rect(62, 9, frame.area());
                self.render_popup_window(frame, popup_area, title, body, theme::PINK);
            }
            PopupMode::Confirm { action } => {
                let (title_line, description) = match action {
                    Action::RestoreLatest => (
                        " ⚠️ Restore Latest ",
                        "This will overwrite the current save files with the most recent backup.",
                    ),
                    Action::RestoreSpecific => (
                        " ⚠️ Restore Backup ",
                        "This will overwrite the current save files with the selected backup.",
                    ),
                    Action::Backup => (
                        " 💾 Confirm Backup ",
                        "Create a new backup archive of the current save files?",
                    ),
                };

                let body = Text::from(vec![
                    Line::from(Span::styled(description, Style::default().fg(theme::TEXT))),
                    Line::raw(""),
                    Line::from(vec![
                        Span::styled(
                            "[Enter]",
                            Style::default()
                                .fg(theme::SUCCESS)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" Confirm   "),
                        Span::styled(
                            "[Esc]",
                            Style::default()
                                .fg(theme::ERROR)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" Cancel"),
                    ]),
                ]);

                let popup_area = centered_fixed_rect(58, 9, frame.area());
                let color = if matches!(action, Action::Backup) {
                    theme::MINT
                } else {
                    theme::ERROR
                };
                self.render_popup_window(frame, popup_area, title_line, body, color);
            }
            PopupMode::SelectBackup => {
                if self.available_backups.is_empty() {
                    return;
                }

                let visible_items = (self.available_backups.len() as u16).min(10);
                let inner_height = visible_items;
                let popup_area = centered_fixed_rect(70, inner_height + 8, frame.area());

                let items: Vec<ListItem> = self
                    .available_backups
                    .iter()
                    .enumerate()
                    .map(|(i, entry)| {
                        let style = if i == self.selected_backup {
                            Style::default()
                                .fg(theme::PINK)
                                .bg(theme::CREAM)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(theme::TEXT)
                        };
                        let icon = if entry.encrypted { "🔒" } else { "📄" };
                        let text = format!(" {} {} ", icon, entry.id);
                        ListItem::new(text).style(style)
                    })
                    .collect();

                self.backup_state.select(Some(self.selected_backup));

                let block = Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(" 📋 Select Backup ")
                    .title_alignment(Alignment::Center)
                    .border_style(Style::default().fg(theme::LAVENDER))
                    .padding(Padding::uniform(1));

                let list = List::new(items).block(block).highlight_symbol("✦ ");

                frame.render_widget(Clear, popup_area);
                frame.render_stateful_widget(list, popup_area, &mut self.backup_state);
            }
            PopupMode::Result { message, is_error } => {
                let title = if *is_error {
                    " ✗ Error "
                } else {
                    " ✓ Success "
                };
                let color = if *is_error {
                    theme::ERROR
                } else {
                    theme::SUCCESS
                };
                let body = Text::styled(message.as_str(), Style::default().fg(color));
                let width = message
                    .lines()
                    .map(|l| l.chars().count())
                    .max()
                    .unwrap_or(40) as u16;
                let clamped_width = width.clamp(40, 72);
                let lines = message.lines().count() as u16;
                let popup_area = centered_fixed_rect(clamped_width + 8, lines + 8, frame.area());
                self.render_popup_window(frame, popup_area, title, body, color);
            }
            PopupMode::None => {}
        }
    }

    fn render_popup_window(
        &self,
        frame: &mut Frame,
        area: Rect,
        title: &str,
        body: Text,
        accent: ratatui::style::Color,
    ) {
        frame.render_widget(Clear, area);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(title)
            .title_alignment(Alignment::Center)
            .border_style(Style::default().fg(accent))
            .padding(Padding::uniform(1));

        let paragraph = Paragraph::new(body)
            .block(block)
            .alignment(Alignment::Center)
            .wrap(ratatui::widgets::Wrap { trim: true });

        frame.render_widget(paragraph, area);
    }
}

fn centered_fixed_rect(width: u16, height: u16, r: Rect) -> Rect {
    let width = width.min(r.width.saturating_sub(4));
    let height = height.min(r.height.saturating_sub(4));

    let v_margin = (r.height.saturating_sub(height)) / 2;
    let h_margin = (r.width.saturating_sub(width)) / 2;

    Rect::new(r.x + h_margin, r.y + v_margin, width, height)
}
