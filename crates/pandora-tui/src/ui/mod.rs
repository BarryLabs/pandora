//! The terminal interface's drawing. Each screen and popup is drawn by its own
//! file here, and this one holds the entry point.

mod dashboard;
mod lists;
mod popups;
mod text;
use text::area_width;
#[cfg(test)]
mod tests;

use crate::app::{App, ItemKind};
use crate::state::{Action, PopupMode, SPINNER, Screen};
use crate::theme::{Palette, palette_for};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::ListState,
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Padding, Paragraph},
};

impl App {
    /// The colors to use.
    const fn palette(&self) -> Palette {
        palette_for(self.config.ui.theme, self.config.ui.no_color)
    }

    pub fn draw(&mut self, frame: &mut Frame) {
        let pal = self.palette();
        let size = frame.area();
        let margin = if size.width < 64 || size.height < 20 {
            1
        } else {
            2
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(margin)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Min(0),
                Constraint::Length(3),
            ])
            .split(frame.area());

        let header = Paragraph::new("Pandora's Box")
            .style(
                Style::default()
                    .fg(pal.highlight)
                    .add_modifier(Modifier::BOLD),
            )
            .alignment(Alignment::Center);
        frame.render_widget(header, chunks[0]);

        // A rule under the title, so the page has a top edge.
        let rule = Paragraph::new("─".repeat(area_width(frame)));
        frame.render_widget(rule.style(Style::default().fg(pal.border)), chunks[1]);

        match self.screen {
            Screen::Dashboard => {
                let size = frame.area();
                self.draw_dashboard(frame, chunks[2], size.width < 64, size.height < 20);
            }
            Screen::Launchers => self.draw_launchers(frame, chunks[2]),
            Screen::Games => self.draw_games(frame, chunks[2]),
            Screen::Actions => self.draw_actions(frame, chunks[2]),
        }

        // The footer has two lines. The top one says what is happening or what
        // just happened. The bottom one always shows the keys, so an error
        // never hides how to get out.
        let status_text = if let Some(job) = &self.job {
            let frame_icon = SPINNER[job.spinner % SPINNER.len()];
            format!("{frame_icon} {}", job.label)
        } else {
            self.message.clone().unwrap_or_default()
        };
        let status_style = match self.message_type {
            crate::state::MessageType::Error => Style::default().fg(pal.error),
            crate::state::MessageType::Info => Style::default().fg(pal.text),
        };

        let footer_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Min(0),
            ])
            .split(chunks[3]);

        frame.render_widget(
            Paragraph::new(status_text)
                .style(status_style)
                .alignment(Alignment::Center),
            footer_chunks[0],
        );
        frame.render_widget(
            Paragraph::new(self.key_row())
                .style(Style::default().fg(pal.border))
                .alignment(Alignment::Center),
            footer_chunks[1],
        );

        if self.show_popup {
            self.draw_popup(frame);
        }
    }
}
