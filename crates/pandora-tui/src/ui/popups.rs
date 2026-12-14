//! Popup windows: passwords, confirmations, choosing a backup, and results.

use super::design::{self, MASK, body, emphasis, muted, popup};
use super::text::display_width;
use super::{App, Palette};
use crate::state::{Action, PopupMode};
use crate::theme::Role;
use pandora_core::format::human_bytes;
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::Style,
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Padding, Paragraph},
};

impl App {
    pub(super) fn draw_popup(&mut self, frame: &mut Frame) {
        let pal = self.palette();
        match &self.popup_mode {
            PopupMode::Encrypt | PopupMode::Decrypt => {
                let encrypting = matches!(self.popup_mode, PopupMode::Encrypt);
                draw_password_popup(frame, &pal, &self.popup_input, encrypting);
            }
            PopupMode::ConfirmEncrypt => {
                draw_confirm_encrypt_popup(frame, &pal);
            }
            PopupMode::Confirm { action } => {
                draw_confirm_popup(frame, &pal, *action, self);
            }
            PopupMode::SelectBackup => {
                draw_select_backup_popup(self, frame, &pal);
            }
            PopupMode::Result { message, is_error } => {
                draw_result_popup(frame, &pal, message, *is_error);
            }
            PopupMode::None => {}
        }
    }
}

/// Draw a titled window with a body of text in the middle of the screen.
pub(super) fn render_popup_window(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    body: Text,
    pal: Palette,
    role: Role,
) {
    frame.render_widget(Clear, area);
    let paragraph = Paragraph::new(body)
        .block(popup(pal, title, role))
        .alignment(Alignment::Center)
        .wrap(ratatui::widgets::Wrap { trim: true });
    frame.render_widget(paragraph, area);
}

pub(super) fn centered_fixed_rect(width: u16, height: u16, r: Rect) -> Rect {
    let width = width.min(r.width.saturating_sub(2));
    let height = height.min(r.height.saturating_sub(2));

    let v_margin = (r.height.saturating_sub(height)) / 2;
    let h_margin = (r.width.saturating_sub(width)) / 2;

    Rect::new(r.x + h_margin, r.y + v_margin, width, height)
}

/// Draw the popup that asks for a password.
fn draw_password_popup(frame: &mut Frame, pal: &Palette, input: &str, encrypting: bool) {
    let (title, label, role) = if encrypting {
        (
            " Encrypt ",
            "Enter a strong password to protect this backup.",
            Role::Accent,
        )
    } else {
        (
            " Decrypt ",
            "Enter the password used to encrypt this backup.",
            Role::AccentAlt,
        )
    };

    let password = input.chars().map(|_| MASK).collect::<String>();
    let placeholder = if password.is_empty() {
        "Type password…"
    } else {
        password.as_str()
    };

    let body = Text::from(vec![
        Line::from(Span::styled(label, body(*pal))),
        Line::raw(""),
        Line::from(Span::styled(placeholder, emphasis(*pal, Role::Highlight))),
    ]);

    let popup_area = centered_fixed_rect(60, 12, frame.area());
    render_popup_window(frame, popup_area, title, body, *pal, role);
}

/// Draw the popup that asks whether a backup should be encrypted.
fn draw_confirm_encrypt_popup(frame: &mut Frame, pal: &Palette) {
    let body = Text::from(vec![Line::from(Span::styled(
        "Would you like to password-protect this backup?",
        body(*pal),
    ))]);

    let popup_area = centered_fixed_rect(62, 9, frame.area());
    render_popup_window(
        frame,
        popup_area,
        " Encrypt Backup? ",
        body,
        *pal,
        Role::Accent,
    );
}

/// Draw the popup that asks the user to confirm an action.
fn draw_confirm_popup(frame: &mut Frame, pal: &Palette, action: Action, app: &App) {
    let (title, description, role) = match action {
        Action::RestoreLatest => (
            " Restore Latest ",
            "This will overwrite the current save files with the most recent backup.",
            Role::Error,
        ),
        Action::RestoreSpecific => (
            " Restore Backup ",
            "This will overwrite the current save files with the selected backup.",
            Role::Error,
        ),
        Action::Backup => (
            " Confirm Backup ",
            "Create a new backup archive of the current save files?",
            Role::AccentAlt,
        ),
        Action::Verify => (
            " Verify Backups ",
            "Check every backup of this game against its checksum?",
            Role::AccentAlt,
        ),
    };

    let mut text = vec![
        Line::from(Span::styled(description, body(*pal))),
        Line::raw(""),
    ];

    if let Some(game) = app.selected_game() {
        text.push(Line::from(Span::styled(
            format!("Game: {}", game.name),
            emphasis(*pal, Role::Accent),
        )));
    }
    if let Some(entry) = app.available_backups.first() {
        text.push(Line::from(Span::styled(
            format!("Backup: {} ({})", entry.id, entry.created),
            emphasis(*pal, Role::AccentAlt),
        )));
    }

    text.push(Line::raw(""));
    text.push(Line::from(vec![
        Span::styled("[Enter]", emphasis(*pal, Role::Success)),
        Span::styled(" Confirm   ", muted(*pal)),
        Span::styled("[Esc]", emphasis(*pal, Role::Error)),
        Span::styled(" Cancel", muted(*pal)),
    ]));

    let popup_area = centered_fixed_rect(58, 11, frame.area());
    render_popup_window(frame, popup_area, title, Text::from(text), *pal, role);
}

/// Draw the list of backups a restore can pick from.
fn draw_select_backup_popup(app: &mut App, frame: &mut Frame, pal: &Palette) {
    if app.available_backups.is_empty() {
        return;
    }

    let visible_items = u16::try_from(app.available_backups.len())
        .unwrap_or(u16::MAX)
        .min(10);
    let popup_area = centered_fixed_rect(70, visible_items + 9, frame.area());

    let items: Vec<ListItem> = app
        .available_backups
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let style = if i == app.selected_backup {
                design::selected(*pal)
            } else {
                Style::default().fg(pal.text_color(Role::Text))
            };
            let icon = if entry.encrypted {
                design::LOCKED
            } else {
                design::PLAIN
            };
            let text = format!(
                " {} {}  {}  {}",
                icon,
                entry.id,
                entry.created,
                human_bytes(entry.size)
            );
            ListItem::new(text).style(style)
        })
        .collect();

    app.backup_state.select(Some(app.selected_backup));

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(pal.border))
        .title(" Select Backup ")
        .title_alignment(Alignment::Center)
        .title_style(emphasis(*pal, Role::Highlight))
        .padding(Padding::uniform(1));

    let list = List::new(items)
        .block(block)
        .highlight_symbol(design::CURSOR);

    frame.render_widget(Clear, popup_area);
    frame.render_stateful_widget(list, popup_area, &mut app.backup_state);
}

/// Draw the popup that reports the result of an action.
fn draw_result_popup(frame: &mut Frame, pal: &Palette, message: &str, is_error: bool) {
    let (title, role) = if is_error {
        (" Error ", Role::Error)
    } else {
        (" Success ", Role::Success)
    };
    let body = Text::styled(message, body(*pal));

    let width =
        u16::try_from(message.lines().map(display_width).max().unwrap_or(40)).unwrap_or(u16::MAX);
    let clamped_width = width.clamp(40, 72);
    let lines = u16::try_from(message.lines().count()).unwrap_or(u16::MAX);

    let popup_area = centered_fixed_rect(clamped_width + 8, lines + 8, frame.area());
    render_popup_window(frame, popup_area, title, body, *pal, role);
}
