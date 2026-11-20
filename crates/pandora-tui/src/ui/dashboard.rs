//! The main screen: the overview tiles, the coverage bar, and the attention list.

use super::text::attention_summary;
use super::{
    Alignment, App, Block, BorderType, Borders, Constraint, Direction, Frame, ItemKind, Layout,
    Line, List, ListItem, ListState, Modifier, Palette, Paragraph, Rect, Span, Style,
};
use pandora_core::format::{human_bytes, time_ago};
impl App {
    /// The overview of everything.
    pub(super) fn draw_dashboard(&self, frame: &mut Frame, area: Rect, narrow: bool, short: bool) {
        let pal = self.palette();

        if self.dashboard.games == 0 && self.dashboard.backups == 0 {
            let msg = if self.job.is_some() {
                "Looking at your saves…"
            } else {
                "Nothing to show yet.\n\nPandora looks for the saves of the games you have played.\nRun `pandora list` to see what it found."
            };
            let msg = Paragraph::new(msg)
                .style(Style::default().fg(pal.text))
                .alignment(Alignment::Center);
            frame.render_widget(msg, area);
            return;
        }

        // The numbers are two by two on a narrow terminal, so the labels have
        // room to be read.
        let tile_rows: u16 = if narrow { 2 } else { 1 };

        // On a short terminal the games that need attention matter more than
        // the bar, so the bar goes.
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

        // On a narrow terminal the numbers are two by two instead of four
        // across, so the labels have room.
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
            (dash.games.to_string(), "games", pal.accent),
            (dash.backups.to_string(), "backups", pal.accent_alt),
            (
                dash.without_backup.to_string(),
                "need a backup",
                if dash.without_backup == 0 {
                    pal.success
                } else {
                    pal.error
                },
            ),
            (human_bytes(dash.size), "on disk", pal.highlight),
        ];

        for (index, (value, label, colour)) in tiles.iter().enumerate() {
            let Some(tile) = areas.get(index) else {
                continue;
            };

            let paragraph = Paragraph::new(value.as_str())
                .style(Style::default().fg(*colour).add_modifier(Modifier::BOLD))
                .alignment(Alignment::Center)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(pal.border))
                        .title(format!(" {label} "))
                        .title_alignment(Alignment::Center)
                        .title_style(Style::default().fg(pal.text)),
                );

            frame.render_widget(paragraph, *tile);
        }
    }

    /// The bar that says how much is backed up.
    pub(super) fn draw_coverage(&self, frame: &mut Frame, area: Rect, pal: &Palette) {
        let dash = &self.dashboard;
        let total = dash.games.max(1);
        let covered = total.saturating_sub(dash.without_backup);
        let percent = covered * 100 / total;

        // The bar takes up half the room, so the numbers beside it can be
        // read without the eye jumping about.
        let bar_width = ((area.width as usize) / 3).clamp(8, 28);
        let filled = bar_width * covered / total;

        let mut lines = vec![Line::from(vec![
            Span::styled(" Coverage ", Style::default().fg(pal.text)),
            Span::styled("█".repeat(filled), Style::default().fg(pal.accent)),
            Span::styled(
                "░".repeat(bar_width - filled),
                Style::default().fg(pal.border),
            ),
            Span::styled(
                format!("  {percent}%"),
                Style::default()
                    .fg(pal.highlight)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {covered}/{total}"),
                Style::default().fg(pal.text),
            ),
        ])];

        // One status line, worked out from both counts. It used to look only
        // at changed saves, so it said "up to date" while games had no backup.
        let status = match (dash.without_backup, dash.changed) {
            (0, 0) => Line::from(Span::styled(
                "          all backed up",
                Style::default().fg(pal.success),
            )),
            (missing, changed) => Line::from(Span::styled(
                format!("          {}", attention_summary(missing, changed)),
                Style::default().fg(pal.accent_alt),
            )),
        };
        lines.push(status);

        frame.render_widget(Paragraph::new(lines), area);
    }

    /// The lists at the bottom: what needs attention, and what happened lately.
    pub(super) fn draw_details(&self, frame: &mut Frame, area: Rect, pal: &Palette, narrow: bool) {
        if narrow {
            self.draw_attention(frame, area, pal);
            return;
        }

        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(area);

        self.draw_attention(frame, columns[0], pal);
        self.draw_side(frame, columns[1], pal);
    }

    /// The games that want the user's attention.
    pub(super) fn draw_attention(&self, frame: &mut Frame, area: Rect, pal: &Palette) {
        let dash = &self.dashboard;

        if dash.items.is_empty() {
            // Nothing needs doing, so the panel says nothing more than the
            // status line above it has already said.
            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Needs attention ")
                .title_alignment(Alignment::Left)
                .border_style(Style::default().fg(pal.border))
                .title_style(Style::default().fg(pal.text));
            frame.render_widget(block, area);
            return;
        }

        let items: Vec<ListItem> = dash
            .items
            .iter()
            .map(|item| {
                let note = match item.kind {
                    ItemKind::NoBackup => "no backup yet".to_string(),
                    ItemKind::Changed => item
                        .changed
                        .and_then(time_ago)
                        .map_or_else(|| "changed".to_string(), |when| format!("changed {when}")),
                };

                let colour = match item.kind {
                    ItemKind::NoBackup => pal.error,
                    ItemKind::Changed => pal.accent_alt,
                };

                let width = area.width.saturating_sub(6) as usize;
                let name_width = width.saturating_sub(note.chars().count() + 2);

                ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("{:<name_width$}", item.game, name_width = name_width),
                        Style::default().fg(pal.text),
                    ),
                    Span::styled(note, Style::default().fg(colour)),
                ]))
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(" Needs attention ")
                    .border_style(Style::default().fg(pal.border))
                    .title_style(Style::default().fg(pal.text)),
            )
            .highlight_style(
                Style::default()
                    .fg(pal.highlight)
                    .bg(pal.highlight_bg)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("› ");

        let mut state = ListState::default();
        state.select(Some(
            self.dashboard_selected
                .min(dash.items.len().saturating_sub(1)),
        ));

        frame.render_stateful_widget(list, area, &mut state);
    }
}
