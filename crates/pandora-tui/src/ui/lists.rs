//! The side and the lists of the main screen: launchers, games, and actions.

use super::text::{key_hints, pad, popup_keys};
use super::{
    Action, Alignment, App, Block, BorderType, Borders, Constraint, Direction, Frame, Layout, Line,
    List, ListItem, Modifier, Palette, Paragraph, Rect, Span, Style,
};
impl App {
    /// How each launcher is doing, and the backups made lately.
    pub(super) fn draw_side(&self, frame: &mut Frame, area: Rect, pal: &Palette) {
        let dash = &self.dashboard;

        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        let counts_width = u16::try_from(
            dash.launchers
                .iter()
                .map(|summary| summary.games.to_string().len() + 3)
                .max()
                .unwrap_or(4),
        )
        .unwrap_or(8);

        let launchers: Vec<ListItem> = dash
            .launchers
            .iter()
            .map(|summary| {
                let covered = summary.backed_up.min(summary.games);
                ListItem::new(Line::from(vec![
                    Span::styled(
                        pad(
                            &summary.name,
                            area.width.saturating_sub(counts_width + 4) as usize,
                        ),
                        Style::default().fg(pal.text),
                    ),
                    Span::styled(
                        format!("{covered}/{}", summary.games),
                        Style::default().fg(if covered == summary.games {
                            pal.success
                        } else {
                            pal.accent_alt
                        }),
                    ),
                ]))
            })
            .collect();

        let list = List::new(launchers).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" By launcher ")
                .border_style(Style::default().fg(pal.border))
                .title_style(Style::default().fg(pal.text)),
        );

        frame.render_widget(list, rows[0]);

        let recent: Vec<ListItem> = dash
            .recent
            .iter()
            .map(|backup| {
                ListItem::new(Line::from(vec![
                    Span::styled(
                        pad(&backup.game, area.width.saturating_sub(20) as usize),
                        Style::default().fg(pal.text),
                    ),
                    Span::styled(
                        backup.created.get(0..16).unwrap_or("").to_string(),
                        Style::default().fg(pal.accent_alt),
                    ),
                ]))
            })
            .collect();

        let list = List::new(recent).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Last backups ")
                .border_style(Style::default().fg(pal.border))
                .title_style(Style::default().fg(pal.text)),
        );

        frame.render_widget(list, rows[1]);
    }

    pub(super) fn draw_launchers(&mut self, frame: &mut Frame, area: Rect) {
        let pal = self.palette();
        if self.launchers.is_empty() {
            let msg = Paragraph::new("No emulator saves were found on this machine.\n\nRun `pandora list --all` to see every supported emulator\nand where Pandora looked for it.")
                .style(Style::default().fg(pal.text))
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
                    .border_style(Style::default().fg(pal.border)),
            )
            .highlight_style(
                Style::default()
                    .fg(pal.accent)
                    .bg(pal.highlight_bg)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("✦ ");

        frame.render_stateful_widget(list, area, &mut self.launcher_state);
    }

    pub(super) fn draw_games(&mut self, frame: &mut Frame, area: Rect) {
        let pal = self.palette();
        if self.filtered.is_empty() {
            let msg = if self.search.is_empty() {
                "No games found! ✨\nPress Esc or q to go back.".to_string()
            } else {
                format!(
                    "No game matches '{}'.\n\nPress Esc to clear the search.",
                    self.search
                )
            };
            let msg = Paragraph::new(msg)
                .style(Style::default().fg(pal.text))
                .alignment(Alignment::Center);
            frame.render_widget(msg, area);
            return;
        }

        let items: Vec<ListItem> = self
            .filtered
            .iter()
            .filter_map(|index| self.games.get(*index))
            .map(|g| {
                // A game that is not installed can still be restored.
                if g.save_path.as_os_str().is_empty() {
                    ListItem::new(format!("{} (not installed)", g.name))
                } else {
                    ListItem::new(g.name.as_str())
                }
            })
            .collect();

        self.game_state.select(Some(self.selected_game));

        let title = match self.launchers.get(self.selected_launcher) {
            Some((_, name)) => format!(" {name} Games "),
            None => " Games ".to_string(),
        };

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(title)
                    .border_style(Style::default().fg(pal.border)),
            )
            .highlight_style(
                Style::default()
                    .fg(pal.accent_alt)
                    .bg(pal.highlight_bg)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("✦ ");

        frame.render_stateful_widget(list, area, &mut self.game_state);
    }

    pub(super) fn draw_actions(&self, frame: &mut Frame, area: Rect) {
        let pal = self.palette();
        let game_name = self
            .selected_game()
            .map_or_else(|| "Unknown".to_string(), |g| g.name.clone());

        let items: Vec<ListItem> = Action::ALL
            .iter()
            .enumerate()
            .map(|(i, action)| {
                let style = if i == self.selected_action {
                    Style::default()
                        .fg(pal.highlight_bg)
                        .bg(pal.accent)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(pal.text)
                };
                ListItem::new(format!(
                    " [{}] {} {} ",
                    action.key(),
                    action.icon(),
                    action.label()
                ))
                .style(style)
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(format!(" Actions ─ {game_name} "))
                    .border_style(Style::default().fg(pal.border)),
            )
            .highlight_symbol("✦ ");

        frame.render_widget(list, area);
    }

    /// The keys to show on the bottom line. While a popup is open these are the
    /// keys the popup answers to, since the keys behind it do nothing.
    pub(super) fn key_row(&self) -> String {
        if self.show_popup {
            return popup_keys(&self.popup_mode).to_string();
        }
        key_hints(self.screen)
    }
}
