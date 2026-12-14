//! Text measuring, layout helpers, and the words for the key hints.

use super::Screen;
use crate::state::PopupMode;
use unicode_width::UnicodeWidthStr;

/// How many terminal cells a string takes.
pub(super) fn display_width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

/// Pad a text to a width, counting the columns it really takes.
///
/// Emojis and other wide characters take two columns, so they have to be
/// counted properly or the columns line up badly.
pub(super) fn pad(text: &str, width: usize) -> String {
    let used = display_width(text);
    if used >= width {
        return text.to_string();
    }
    format!("{text}{}", " ".repeat(width - used))
}

/// Shorten a text to fit in `width` cells, with an ellipsis when it is cut.
pub(super) fn truncate(text: &str, width: usize) -> String {
    if display_width(text) <= width {
        return text.to_string();
    }
    if width <= 1 {
        return "…".chars().take(width).collect();
    }

    let mut end = 0;
    let limit = width - 1;
    for (index, ch) in text.char_indices() {
        let next = UnicodeWidthStr::width(&text[..index + ch.len_utf8()]);
        if next > limit {
            break;
        }
        end = index + ch.len_utf8();
    }
    format!("{}…", &text[..end])
}

/// Clip or pad a text to exactly `width` cells, so columns stay aligned.
pub(super) fn fit(text: &str, width: usize) -> String {
    pad(&truncate(text, width), width)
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
/// `t` changes the theme. The hints get shorter on narrow terminals so the
/// important ones are never clipped off the right edge.
pub(super) fn key_hints(screen: Screen, width: usize) -> String {
    let compact = width < 92;
    let tiny = width < 68;
    let keys: &[(&str, &str)] = match screen {
        Screen::Dashboard => {
            if tiny {
                &[("t", "theme"), ("q", "quit")]
            } else if compact {
                &[
                    ("Enter", "open"),
                    ("r", "refresh"),
                    ("t", "theme"),
                    ("q", "quit"),
                ]
            } else {
                &[
                    ("↑↓", "choose"),
                    ("Enter", "open"),
                    ("r", "refresh"),
                    ("t", "theme"),
                    ("q", "quit"),
                ]
            }
        }
        Screen::Launchers => {
            if tiny {
                &[("Esc", "back"), ("q", "quit")]
            } else if compact {
                &[
                    ("Enter", "open"),
                    ("b", "back up all"),
                    ("t", "theme"),
                    ("Esc", "back"),
                    ("q", "quit"),
                ]
            } else {
                &[
                    ("↑↓", "choose"),
                    ("Enter", "open"),
                    ("b", "back up all"),
                    ("t", "theme"),
                    ("Esc", "back"),
                    ("q", "quit"),
                ]
            }
        }
        Screen::Games => {
            if tiny {
                &[("/", "search"), ("Esc", "back"), ("q", "quit")]
            } else if compact {
                &[
                    ("/", "search"),
                    ("Enter", "actions"),
                    ("Esc", "back"),
                    ("q", "quit"),
                ]
            } else {
                &[
                    ("/", "search"),
                    ("↑↓", "choose"),
                    ("Enter", "actions"),
                    ("Esc", "back"),
                    ("q", "quit"),
                ]
            }
        }
        Screen::Actions => {
            if tiny {
                &[("1-4", "pick"), ("Esc", "back"), ("q", "quit")]
            } else if compact {
                &[
                    ("1-4", "quick pick"),
                    ("Enter", "confirm"),
                    ("Esc", "back"),
                    ("q", "quit"),
                ]
            } else {
                &[
                    ("1-4", "quick pick"),
                    ("↑↓", "choose"),
                    ("Enter", "confirm"),
                    ("Esc", "back"),
                    ("q", "quit"),
                ]
            }
        }
    };

    keys.iter()
        .map(|(key, verb)| format!("[{key}] {verb}"))
        .collect::<Vec<_>>()
        .join("   ")
}

/// The hints shown while a search is active on the games screen.
///
/// Typing goes to the search field, so global shortcuts are not advertised
/// until the search is cleared with `Esc` or accepted with `Enter`.
pub(super) const fn search_hints(width: usize) -> &'static str {
    if width < 72 {
        "[type] search   [Enter] actions   [Esc] clear"
    } else {
        "[type] search   [↑↓] choose   [Enter] actions   [Esc] clear"
    }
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

#[cfg(test)]
mod tests {
    use super::{display_width, fit, truncate};

    #[test]
    fn wide_characters_are_clipped_by_display_width() {
        assert_eq!(truncate("日本語のゲーム", 5), "日本…");
        assert_eq!(fit("abc", 6), "abc   ");
        assert_eq!(display_width("abc"), 3);
    }
}
