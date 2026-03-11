use crate::tui::app::App;
use crate::tui::state::{Action, PopupMode, Screen};
use crate::tui::theme;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph},
};

impl App {
    pub fn draw(&self, frame: &mut Frame) {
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
            .highlight_symbol("❀ ");

        frame.render_widget(list, area);
    }

    fn draw_popup(&self, frame: &mut Frame) {
        let area = frame.area();

        match &self.popup_mode {
            PopupMode::Encrypt => {
                let popup_area = centered_rect(50, 40, area);
                frame.render_widget(Clear, popup_area);

                let content = format!(
                    "Enter encryption password:\n\n{}\n\n[Enter] Confirm | [Esc] Cancel",
                    "*".repeat(self.popup_input.len())
                );
                let popup = Paragraph::new(content)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(" 🔐 Encrypt Backup ")
                            .border_style(Style::default().fg(theme::PINK)),
                    )
                    .alignment(Alignment::Center);
                frame.render_widget(popup, popup_area);
            }
            PopupMode::Decrypt => {
                let popup_area = centered_rect(50, 40, area);
                frame.render_widget(Clear, popup_area);

                let content = format!(
                    "Enter decryption password:\n\n{}\n\n[Enter] Confirm | [Esc] Cancel",
                    "*".repeat(self.popup_input.len())
                );
                let popup = Paragraph::new(content)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(" 🔓 Decrypt Backup ")
                            .border_style(Style::default().fg(theme::PINK)),
                    )
                    .alignment(Alignment::Center);
                frame.render_widget(popup, popup_area);
            }
            PopupMode::ConfirmEncrypt => {
                let popup_area = centered_rect(50, 40, area);
                frame.render_widget(Clear, popup_area);

                let content = "Encrypt this backup?\n\n[y] Yes - password protect\n[n/Enter] No - plain text\n\n[Esc] Cancel";
                let popup = Paragraph::new(content)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(" 🔐 Encrypt? ")
                            .border_style(Style::default().fg(theme::PINK)),
                    )
                    .alignment(Alignment::Center);
                frame.render_widget(popup, popup_area);
            }
            PopupMode::Confirm { action } => {
                let popup_area = centered_rect(60, 40, area);
                frame.render_widget(Clear, popup_area);

                let description = match action {
                    Action::RestoreLatest => {
                        "Restore the most recent backup?\n\nThis will OVERWRITE current save files!"
                    }
                    Action::RestoreSpecific => {
                        "Restore the selected backup?\n\nThis will OVERWRITE current save files!"
                    }
                    Action::Backup => "Create backup of current saves?",
                };

                let content = format!("{}\n\n[Enter] Confirm | [Esc] Cancel", description);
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
            PopupMode::SelectBackup => {
                if self.available_backups.is_empty() {
                    return;
                }

                let visible_items = (self.available_backups.len() as u16).min(10);
                let popup_height = visible_items + 4;
                let popup_area = centered_rect(70, popup_height, area);
                frame.render_widget(Clear, popup_area);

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
                            .title(" 📋 Select Backup ")
                            .border_style(Style::default().fg(theme::LAVENDER)),
                    )
                    .highlight_symbol("❀ ");

                frame.render_stateful_widget(list, popup_area, &mut state);
            }
            PopupMode::Result { message, is_error } => {
                let popup_area = centered_rect(60, 50, area);
                frame.render_widget(Clear, popup_area);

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
            PopupMode::None => {}
        }
    }
}

fn centered_rect(percent_x: u16, height: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(height),
            Constraint::Min(1),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
