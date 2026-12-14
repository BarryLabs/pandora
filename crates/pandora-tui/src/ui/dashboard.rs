//! The main screen: the overview tiles, the coverage bar, and the attention list.

use super::design::{
    self, ATTENTION, BAR_EMPTY, BAR_FULL, BAR_TICK, body, emphasis, muted, panel, selected,
};
use super::text::{attention_summary, display_width, fit};
use super::{App, Palette};
use crate::app::ItemKind;
use crate::theme::Role;
use pandora_core::format::{human_bytes, time_ago};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem, ListState, Paragraph},
};

impl App {
    /// The overview of everything.
    pub(super) fn draw_dashboard(&self, frame: &mut Frame, area: Rect, narrow: bool, short: bool) {
        let pal = self.palette();

        if self.dashboard.games == 0 && self.dashboard.backups == 0 {
            let msg = if self.job.is_some() || self.dashboard_job.is_some() {
                "Looking at your saves…"
            } else {
                "Nothing to show yet.\n\nPandora looks for the saves of the games you have played.\nRun `pandora list` to see what it found."
            };
            let msg = Paragraph::new(msg)
                .style(body(pal))
                .alignment(Alignment::Center);
            frame.render_widget(msg, area);
            return;
        }

        let tile_rows: u16 = if narrow { 2 } else { 1 };

        let constraints = if short {
            vec![Constraint::Length(3 * tile_rows), Constraint::Min(0)]
        } else {
            vec![
                Constraint::Length(3 * tile_rows),
                Constraint::Length(3),
                Constraint::Min(0),
            ]
        };

        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints(constraints)
            .split(area);

        self.draw_tiles(frame, rows[0], &pal, narrow);

        let (details, coverage) = if short {
            (rows[1], None)
        } else {
            (rows[2], Some(rows[1]))
        };

        if let Some(coverage) = coverage {
            self.draw_coverage(frame, coverage, &pal);
        }

        self.draw_details(frame, details, &pal, narrow);
    }

    /// The row of numbers at the top.
    pub(super) fn draw_tiles(&self, frame: &mut Frame, area: Rect, pal: &Palette, narrow: bool) {
        let dash = &self.dashboard;

        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints(if narrow {
                vec![Constraint::Percentage(50), Constraint::Percentage(50)]
            } else {
                vec![Constraint::Percentage(100)]
            })
            .split(area);

        let areas: Vec<Rect> = rows
            .iter()
            .flat_map(|row| {
                Layout::default()
                    .direction(Direction::Horizontal)
                    .spacing(1)
                    .constraints(if narrow {
                        vec![Constraint::Percentage(50), Constraint::Percentage(50)]
                    } else {
                        vec![
                            Constraint::Percentage(25),
                            Constraint::Percentage(25),
                            Constraint::Percentage(25),
                            Constraint::Percentage(25),
                        ]
                    })
                    .split(*row)
                    .to_vec()
            })
            .collect();

        let tiles = [
            (dash.games.to_string(), "games", Role::Accent),
            (dash.backups.to_string(), "backups", Role::AccentAlt),
            (
                dash.without_backup.to_string(),
                "need a backup",
                if dash.without_backup == 0 {
                    Role::Success
                } else {
                    Role::Error
                },
            ),
            (human_bytes(dash.size), "on disk", Role::Highlight),
        ];

        for (index, (value, label, role)) in tiles.iter().enumerate() {
            let Some(tile) = areas.get(index) else {
                continue;
            };
            let inner_width = design::inner_width(tile.width);
            let value = fit(value, inner_width);

            let paragraph = Paragraph::new(value)
                .style(emphasis(*pal, *role))
                .alignment(Alignment::Center)
                .block(panel(*pal, format!(" {label} ")));

            frame.render_widget(paragraph, *tile);
        }
    }

    /// The bar that says how much is backed up, with quarter marks.
    pub(super) fn draw_coverage(&self, frame: &mut Frame, area: Rect, pal: &Palette) {
        let dash = &self.dashboard;
        let total = dash.games.max(1);
        let covered = total.saturating_sub(dash.without_backup);
        let percent = covered.saturating_mul(100) / total;

        let bar_width = (usize::from(area.width) / 3).clamp(8, 28);
        let filled = bar_width * covered / total;

        let mut cells = vec![BAR_EMPTY; bar_width];
        for mark in 1..4 {
            let position = bar_width * mark / 4;
            if position < bar_width {
                cells[position] = BAR_TICK;
            }
        }
        for cell in &mut cells[..filled] {
            if *cell != BAR_TICK {
                *cell = BAR_FULL;
            }
        }
        let gauge: String = cells[..filled].iter().collect();
        let rest: String = cells[filled..].iter().collect();

        let percent_label = format!("  {percent}%");
        let count_label = format!("  {covered}/{total}");
        let first_line = Line::from(vec![
            Span::styled(" Coverage ", body(*pal)),
            Span::styled(gauge, emphasis(*pal, Role::Accent)),
            Span::styled(rest, Style::default().fg(pal.border)),
            Span::styled(percent_label, emphasis(*pal, Role::Highlight)),
            Span::styled(count_label, muted(*pal)),
        ]);

        let indent = display_width(" Coverage ")
            + bar_width
            + display_width(&format!("  {percent}%  {covered}/{total}"));
        let summary = attention_summary(dash.without_backup, dash.changed);
        let status = if dash.without_backup == 0 && dash.changed == 0 {
            "all backed up"
        } else {
            summary.as_str()
        };
        let role = if dash.without_backup == 0 && dash.changed == 0 {
            Role::Success
        } else {
            Role::AccentAlt
        };

        // Indent the status under the gauge when it fits, or start at the
        // left edge so a long summary is never clipped.
        let indent = if indent + display_width(status) <= usize::from(area.width) {
            indent
        } else {
            0
        };
        let lines = vec![
            first_line,
            Line::from(vec![
                Span::raw(" ".repeat(indent)),
                Span::styled(status, emphasis(*pal, role)),
            ]),
        ];

        frame.render_widget(Paragraph::new(lines), area);
    }

    /// The lists at the bottom: what needs attention, and what happened lately.
    pub(super) fn draw_details(&self, frame: &mut Frame, area: Rect, pal: &Palette, narrow: bool) {
        if narrow {
            self.draw_attention(frame, area, pal);
            return;
        }

        let (primary, _) = design::split_golden(area.width);
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .spacing(1)
            .constraints([Constraint::Length(primary), Constraint::Min(0)])
            .split(area);

        self.draw_attention(frame, columns[0], pal);
        self.draw_side(frame, columns[1], pal);
    }

    /// The games that want the user's attention.
    pub(super) fn draw_attention(&self, frame: &mut Frame, area: Rect, pal: &Palette) {
        let dash = &self.dashboard;

        if dash.items.is_empty() {
            let block = panel(*pal, " Needs attention ");
            frame.render_widget(block, area);
            return;
        }

        let width = design::inner_width(area.width).saturating_sub(2);
        let items: Vec<ListItem> = dash
            .items
            .iter()
            .map(|item| {
                let (note, role) = match item.kind {
                    ItemKind::NoBackup => ("no backup yet".to_string(), Role::Error),
                    ItemKind::Changed => (
                        item.changed.and_then(time_ago).map_or_else(
                            || "changed".to_string(),
                            |when| format!("changed {when}"),
                        ),
                        Role::AccentAlt,
                    ),
                };

                let name_width = width.saturating_sub(display_width(&note) + 5);
                let name = fit(&format!("{ATTENTION} {}", item.game), name_width);

                ListItem::new(Line::from(vec![
                    Span::styled(name, body(*pal)),
                    Span::raw(" "),
                    Span::styled(note, emphasis(*pal, role)),
                ]))
            })
            .collect();

        let list = List::new(items)
            .block(panel(*pal, " Needs attention "))
            .highlight_style(selected(*pal))
            .highlight_symbol("› ");

        let mut state = ListState::default();
        state.select(Some(
            self.dashboard_selected
                .min(dash.items.len().saturating_sub(1)),
        ));

        frame.render_stateful_widget(list, area, &mut state);
    }
}
