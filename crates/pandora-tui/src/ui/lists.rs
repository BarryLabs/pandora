//! The side and the lists of the main screen: launchers, games, and actions.

use super::design::{self, body, emphasis, panel, selected};
use super::text::{fit, key_hints, pad, popup_keys, search_hints};
use super::{App, Palette};
use crate::state::Action;
use crate::theme::Role;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph},
};

impl App {
    /// How each launcher is doing, and the backups made lately.
    pub(super) fn draw_side(&self, frame: &mut Frame, area: Rect, pal: &Palette) {
        let dash = &self.dashboard;

        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        let counts_width = dash
            .launchers
            .iter()
            .map(|summary| format!("{}/{}", summary.backed_up.min(summary.games), summary.games))
            .map(|text| super::text::display_width(&text))
            .max()
            .unwrap_or(3)
            .min(design::inner_width(area.width).saturating_sub(2));

        let counts_u16 = u16::try_from(counts_width).unwrap_or(u16::MAX);
        let name_width =
            area.width
                .saturating_sub(design::PANEL_INSET + 2 + counts_u16 + 1) as usize;

        let launchers: Vec<ListItem> = dash
            .launchers
            .iter()
            .map(|summary| {
                let covered = summary.backed_up.min(summary.games);
                let role = if covered == summary.games {
                    Role::Success
                } else {
                    Role::AccentAlt
                };
                ListItem::new(Line::from(vec![
                    Span::styled(fit(&summary.name, name_width), body(*pal)),
                    Span::raw(" "),
                    Span::styled(
                        pad(&format!("{covered}/{}", summary.games), counts_width),
                        emphasis(*pal, role),
                    ),
                ]))
            })
            .collect();

        let list = List::new(launchers).block(panel(*pal, " By launcher "));
        frame.render_widget(list, rows[0]);

        let stamp_width = 16usize;
        let recent_width = usize::from(area.width.saturating_sub(
            design::PANEL_INSET + 2 + u16::try_from(stamp_width).unwrap_or(u16::MAX) + 1,
        ));
        let recent: Vec<ListItem> = dash
            .recent
            .iter()
            .map(|backup| {
                ListItem::new(Line::from(vec![
                    Span::styled(fit(&backup.game, recent_width), body(*pal)),
                    Span::raw(" "),
                    Span::styled(
                        pad(backup.created.get(0..16).unwrap_or(""), stamp_width),
                        emphasis(*pal, Role::AccentAlt),
                    ),
                ]))
            })
            .collect();

        let list = List::new(recent).block(panel(*pal, " Last backups "));
        frame.render_widget(list, rows[1]);
    }

    pub(super) fn draw_launchers(&mut self, frame: &mut Frame, area: Rect) {
        let pal = self.palette();
        if self.launchers.is_empty() {
            let msg = Paragraph::new("No emulator saves were found on this machine.\n\nRun `pandora list --all` to see every supported emulator\nand where Pandora looked for it.")
                .style(body(pal))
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
            .block(panel(
                pal,
                format!(" Launchers ({}) ", self.launchers.len()),
            ))
            .highlight_style(selected(pal))
            .highlight_symbol(design::CURSOR);

        frame.render_stateful_widget(list, area, &mut self.launcher_state);
    }

    pub(super) fn draw_games(&mut self, frame: &mut Frame, area: Rect) {
        let pal = self.palette();
        if self.filtered.is_empty() {
            let msg = if self.search.is_empty() {
                "No games found!\nPress Esc or q to go back.".to_string()
            } else {
                format!(
                    "No game matches '{}'.\n\nPress Esc to clear the search.",
                    self.search
                )
            };
            let msg = Paragraph::new(msg)
                .style(body(pal))
                .alignment(Alignment::Center);
            frame.render_widget(msg, area);
            return;
        }

        let items: Vec<ListItem> = self
            .filtered
            .iter()
            .filter_map(|index| self.games.get(*index))
            .map(|g| {
                if g.save_path.as_os_str().is_empty() {
                    ListItem::new(format!("{} (not installed)", g.name))
                } else {
                    ListItem::new(g.name.as_str())
                }
            })
            .collect();

        self.game_state.select(Some(self.selected_game));

        let title = match self.launchers.get(self.selected_launcher) {
            Some((_, name)) if self.search.is_empty() => format!(" {name} Games "),
            Some((_, name)) => format!(" {name} Games ─ /{} ", self.search),
            None => " Games ".to_string(),
        };

        let list = List::new(items)
            .block(panel(pal, title))
            .highlight_style(selected(pal))
            .highlight_symbol(design::CURSOR);

        frame.render_stateful_widget(list, area, &mut self.game_state);
    }

    pub(super) fn draw_actions(&self, frame: &mut Frame, area: Rect) {
        let pal = self.palette();
        let game_name = self
            .selected_game()
            .map_or_else(|| "Unknown".to_string(), |g| g.name.clone());
        let width = design::inner_width(area.width).saturating_sub(2);

        let items: Vec<ListItem> = Action::ALL
            .iter()
            .enumerate()
            .map(|(i, action)| {
                let style = if i == self.selected_action {
                    selected(pal)
                } else {
                    Style::default().fg(pal.text_color(Role::Text))
                };
                let label = format!(" [{}] {}", action.key(), action.label());
                ListItem::new(fit(&label, width)).style(style)
            })
            .collect();

        let list = List::new(items)
            .block(panel(
                pal,
                format!(" Actions ─ {} ", fit(&game_name, width)),
            ))
            .highlight_symbol(design::CURSOR);

        frame.render_widget(list, area);
    }

    /// The keys to show on the bottom line. While a popup is open these are the
    /// keys the popup answers to, since the keys behind it do nothing.
    pub(crate) fn key_row(&self, width: usize) -> String {
        if self.show_popup {
            return popup_keys(&self.popup_mode).to_string();
        }
        if self.searching {
            return search_hints(width).to_string();
        }
        key_hints(self.screen, width)
    }
}
