//! The terminal interface's drawing. Each screen and popup is drawn by its own
//! file here, and this one holds the entry point and the shared chrome.

mod dashboard;
mod design;
mod lists;
mod popups;
mod text;
use design::{body, emphasis, muted};
#[cfg(test)]
mod tests;

use crate::app::App;
use crate::state::{MessageType, SPINNER, Screen};
use crate::theme::{Palette, Role, palette_for};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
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

        let inner_width = usize::from(chunks[0].width);
        let brand = Span::styled(" Pandora's Box ", emphasis(pal, Role::Highlight));
        let theme = Span::styled(format!(" {} ", self.config.ui.theme.label()), muted(pal));
        let gap = inner_width.saturating_sub(brand.width() + theme.width());
        let header = Line::from(vec![brand, Span::raw(" ".repeat(gap)), theme]);
        frame.render_widget(Paragraph::new(header), chunks[0]);

        let rule = Paragraph::new("─".repeat(inner_width)).style(Style::default().fg(pal.border));
        frame.render_widget(rule, chunks[1]);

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
        let status = self.status_line(pal);
        let status_style = match self.message_type {
            MessageType::Error => Style::default().fg(pal.text_color(Role::Error)),
            MessageType::Info => body(pal),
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
            Paragraph::new(status)
                .style(status_style)
                .alignment(Alignment::Center),
            footer_chunks[0],
        );
        frame.render_widget(
            Paragraph::new(self.key_row(usize::from(size.width)))
                .style(muted(pal))
                .alignment(Alignment::Center),
            footer_chunks[1],
        );

        if self.show_popup {
            self.draw_popup(frame);
        }
    }

    /// A spinner while work is running, or the last message otherwise.
    fn status_line(&self, pal: Palette) -> Line<'static> {
        let job = self.job.as_ref().or(self.dashboard_job.as_ref());
        if let Some(job) = job {
            let frame_icon = SPINNER[job.spinner % SPINNER.len()];
            return Line::from(vec![
                Span::styled(format!("{frame_icon} "), emphasis(pal, Role::Highlight)),
                Span::styled(job.label.clone(), body(pal)),
            ]);
        }

        match (&self.message, self.message_type) {
            (Some(message), MessageType::Error) => Line::from(vec![
                Span::styled("✗ ", emphasis(pal, Role::Error)),
                Span::styled(message.clone(), body(pal)),
            ]),
            (Some(message), MessageType::Info) => Line::from(Span::styled(
                message.clone(),
                emphasis(pal, Role::AccentAlt),
            )),
            (None, _) => Line::raw(""),
        }
    }
}
