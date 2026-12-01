//! Text and layout helpers, and the words for the key hints.

use super::{Frame, PopupMode, Screen};
use unicode_width::UnicodeWidthStr;

/// How wide the frame is.
pub(super) const fn area_width(frame: &Frame) -> usize {
    frame.area().width as usize
}

/// Pad a text to a width, counting the columns it really takes.
///
/// Emojis and other wide characters take two columns, so they have to be
/// counted properly or the columns line up badly.
pub(super) fn pad(text: &str, width: usize) -> String {
    let used = UnicodeWidthStr::width(text);
    if used >= width {
        return text.to_string();
    }
    format!("{text}{}", " ".repeat(width - used))
}

/// The keys a popup answers to, in the same words as the rest of the screen.
pub(super) const fn popup_keys(mode: &PopupMode) -> &'static str {
    match mode {
        PopupMode::Encrypt | PopupMode::Decrypt => "[Enter] continue   [Esc] cancel",
        PopupMode::ConfirmEncrypt => "[y] encrypt   [n/Enter] skip   [Esc] cancel",
        PopupMode::Confirm { .. } => "[Enter] confirm   [Esc] cancel",
        PopupMode::SelectBackup => "[↑↓] choose   [Enter] restore   [d] delete   [Esc] cancel",
        PopupMode::Result { .. } => "[Enter] or [Esc] close",
        PopupMode::None => "",
    }
}

/// The keys a screen answers to, in the same words on every screen. A key
/// means the same thing wherever it appears: `Esc` goes back, `q` quits,
/// `t` changes the theme.
pub(super) fn key_hints(screen: Screen) -> String {
    let keys: &[(&str, &str)] = match screen {
        Screen::Dashboard => &[
            ("↑↓", "choose"),
            ("Enter", "open"),
            ("r", "refresh"),
            ("t", "theme"),
            ("q", "quit"),
        ],
        Screen::Launchers => &[
            ("↑↓", "choose"),
            ("Enter", "open"),
            ("b", "back up all"),
            ("t", "theme"),
            ("Esc", "back"),
            ("q", "quit"),
        ],
        Screen::Games => &[
            ("type", "search"),
            ("↑↓", "choose"),
            ("Enter", "actions"),
            ("Esc", "back"),
            ("q", "quit"),
        ],
        Screen::Actions => &[
            ("1-4", "quick pick"),
            ("↑↓", "choose"),
            ("Enter", "confirm"),
            ("Esc", "back"),
            ("q", "quit"),
        ],
    };

    keys.iter()
        .map(|(key, verb)| format!("[{key}] {verb}"))
        .collect::<Vec<_>>()
        .join("   ")
}

/// The one-line summary of what needs doing, for when something does.
pub(super) fn attention_summary(missing: usize, changed: usize) -> String {
    match (missing, changed) {
        (0, changed) => format!("{changed} changed since their last backup"),
        (missing, 0) => format!("{missing} without a backup"),
        (missing, changed) => {
            format!("{missing} without a backup, {changed} changed since their last backup")
        }
    }
}
