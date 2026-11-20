//! Popup windows: passwords, confirmations, choosing a backup, and results.

use super::{
    Action, Alignment, App, Block, BorderType, Borders, Clear, Frame, Line, List, ListItem,
    Modifier, Padding, Palette, Paragraph, PopupMode, Rect, Span, Style, Text,
};
use pandora_core::format::human_bytes;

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

pub(super) fn centered_fixed_rect(width: u16, height: u16, r: Rect) -> Rect {
    let width = width.min(r.width.saturating_sub(4));
    let height = height.min(r.height.saturating_sub(4));

    let v_margin = (r.height.saturating_sub(height)) / 2;
    let h_margin = (r.width.saturating_sub(width)) / 2;

    Rect::new(r.x + h_margin, r.y + v_margin, width, height)
}

/// Draw the popup that asks for a password.
fn draw_password_popup(frame: &mut Frame, pal: &Palette, input: &str, encrypting: bool) {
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

    let password = input.chars().map(|_| '●').collect::<String>();
    let placeholder = if password.is_empty() {
        "Type password…"
    } else {
        password.as_str()
    };

    let body = Text::from(vec![
        Line::from(Span::styled(label, Style::default().fg(pal.text))),
        Line::raw(""),
        Line::from(Span::styled(
            placeholder,
            Style::default().fg(pal.accent).add_modifier(Modifier::BOLD),
        )),
    ]);

    let popup_area = centered_fixed_rect(60, 12, frame.area());
    render_popup_window(frame, popup_area, title, body, pal.accent);
}

/// Draw the popup that asks whether a backup should be encrypted.
fn draw_confirm_encrypt_popup(frame: &mut Frame, pal: &Palette) {
    let body = Text::from(vec![Line::from(Span::styled(
        "Would you like to password-protect this backup?",
        Style::default().fg(pal.text),
    ))]);

    let popup_area = centered_fixed_rect(62, 9, frame.area());
    render_popup_window(frame, popup_area, " 🔐 Encrypt Backup? ", body, pal.accent);
}

/// Draw the popup that asks the user to confirm an action.
fn draw_confirm_popup(frame: &mut Frame, pal: &Palette, action: Action, app: &App) {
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
        Action::Verify => (
            " 🔍 Verify Backups ",
            "Check every backup of this game against its checksum?",
        ),
    };

    let mut body = vec![
        Line::from(Span::styled(description, Style::default().fg(pal.text))),
        Line::raw(""),
    ];

    // Say what is about to happen, so it is not a surprise.
    if let Some(game) = app.selected_game() {
        body.push(Line::from(Span::styled(
            format!("Game: {}", game.name),
            Style::default().fg(pal.accent_alt),
        )));
    }
    if let Some(entry) = app.available_backups.first() {
        body.push(Line::from(Span::styled(
            format!("Backup: {} ({})", entry.id, entry.created),
            Style::default().fg(pal.accent_alt),
        )));
    }

    body.push(Line::raw(""));
    body.push(Line::from(vec![
        Span::styled(
            "[Enter]",
            Style::default()
                .fg(pal.success)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" Confirm   "),
        Span::styled(
            "[Esc]",
            Style::default().fg(pal.error).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" Cancel"),
    ]));

    let popup_area = centered_fixed_rect(58, 11, frame.area());
    let color = if matches!(action, Action::Backup | Action::Verify) {
        pal.accent_alt
    } else {
        pal.error
    };
    render_popup_window(frame, popup_area, title_line, Text::from(body), color);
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
                Style::default()
                    .fg(pal.accent)
                    .bg(pal.highlight_bg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(pal.text)
            };
            let icon = if entry.encrypted { "🔒" } else { "📄" };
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
        .title(" 📋 Select Backup ")
        .title_alignment(Alignment::Center)
        .border_style(Style::default().fg(pal.border))
        .padding(Padding::uniform(1));

    let list = List::new(items).block(block).highlight_symbol("✦ ");

    frame.render_widget(Clear, popup_area);
    frame.render_stateful_widget(list, popup_area, &mut app.backup_state);
}

/// Draw the popup that reports the result of an action.
fn draw_result_popup(frame: &mut Frame, pal: &Palette, message: &str, is_error: bool) {
    let title = if is_error {
        " ✗ Error "
    } else {
        " ✓ Success "
    };
    let color = if is_error { pal.error } else { pal.success };
    let body = Text::styled(message, Style::default().fg(color));

    let width = u16::try_from(
        message
            .lines()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(40),
    )
    .unwrap_or(u16::MAX);
    let clamped_width = width.clamp(40, 72);
    let lines = u16::try_from(message.lines().count()).unwrap_or(u16::MAX);

    let popup_area = centered_fixed_rect(clamped_width + 8, lines + 8, frame.area());
    render_popup_window(frame, popup_area, title, body, color);
}
