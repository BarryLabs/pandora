//! How the command line looks: colour, headings, and aligned columns.
//!
//! Colour is only used when a person is looking at the terminal. It is turned
//! off when output is piped or redirected, when `NO_COLOR` is set, or when
//! `--no-color` or the `ui.no_color` setting asks for it.

use anstyle::{AnsiColor, Color, Style};
use std::io::IsTerminal;
use std::sync::OnceLock;
use unicode_width::UnicodeWidthStr;

static COLOUR: OnceLock<bool> = OnceLock::new();

/// Decide once whether to use colour. Call this before anything is printed.
pub fn init(no_color: bool) {
    let enabled =
        !no_color && std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal();
    let _ = COLOUR.set(enabled);
}

/// Whether colour is in use.
pub fn colour() -> bool {
    *COLOUR.get().unwrap_or(&false)
}

fn paint(text: &str, style: Style) -> String {
    if colour() {
        format!("{style}{text}{style:#}")
    } else {
        text.to_string()
    }
}

/// A heading for a section of output.
pub fn heading(text: &str) -> String {
    paint(text, Style::new().bold())
}

/// Text that matters less, such as paths and counts of nothing.
pub fn muted(text: &str) -> String {
    paint(
        text,
        Style::new().fg_color(Some(Color::Ansi(AnsiColor::BrightBlack))),
    )
}

/// Text that says something went well.
pub fn good(text: &str) -> String {
    paint(
        text,
        Style::new().fg_color(Some(Color::Ansi(AnsiColor::Green))),
    )
}

/// Text that says something needs doing.
pub fn warn(text: &str) -> String {
    paint(
        text,
        Style::new().fg_color(Some(Color::Ansi(AnsiColor::Yellow))),
    )
}

/// Text that says something failed.
pub fn bad(text: &str) -> String {
    paint(
        text,
        Style::new().fg_color(Some(Color::Ansi(AnsiColor::Red))),
    )
}

/// Pad text to a width, counting display cells only, so colour codes and wide
/// characters do not throw the columns out.
pub fn pad(text: &str, width: usize) -> String {
    let visible = text.width();
    let padding = width.saturating_sub(visible);
    format!("{text}{}", " ".repeat(padding))
}

/// Right-align a number to a width.
pub fn num(value: impl std::fmt::Display, width: usize) -> String {
    format!("{value:>width$}")
}

/// A table: a header row, then rows, with each column as wide as its widest
/// cell. The last column is left as it is, so long text is not padded.
pub fn table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = headers.iter().map(|h| h.width()).collect();
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if let Some(width) = widths.get_mut(i) {
                *width = (*width).max(visible_len(cell));
            }
        }
    }

    let mut out = String::new();
    let header_line: Vec<String> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| {
            if i + 1 == headers.len() {
                h.to_string()
            } else {
                pad(h, widths[i])
            }
        })
        .collect();
    out.push_str(&heading(&header_line.join("  ")));
    out.push('\n');

    for row in rows {
        let cells: Vec<String> = row
            .iter()
            .enumerate()
            .map(|(i, cell)| {
                if i + 1 == row.len() {
                    cell.clone()
                } else {
                    pad_visible(cell, widths[i])
                }
            })
            .collect();
        out.push_str(&cells.join("  "));
        out.push('\n');
    }

    out
}

/// The display width of text as it is seen, without colour codes.
fn visible_len(text: &str) -> usize {
    let mut in_escape = false;
    let mut plain = String::new();
    for ch in text.chars() {
        if in_escape {
            if ch.is_ascii_alphabetic() {
                in_escape = false;
            }
        } else if ch == '\u{1b}' {
            in_escape = true;
        } else {
            plain.push(ch);
        }
    }
    plain.width()
}

/// Pad text that may hold colour codes, to a visible width.
fn pad_visible(text: &str, width: usize) -> String {
    let padding = width.saturating_sub(visible_len(text));
    format!("{text}{}", " ".repeat(padding))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_counts_visible_characters_only() {
        assert_eq!(visible_len("\u{1b}[1mabc\u{1b}[0m"), 3);
        assert_eq!(
            pad_visible("\u{1b}[1mab\u{1b}[0m", 4),
            "\u{1b}[1mab\u{1b}[0m  "
        );
    }

    #[test]
    fn wide_characters_take_their_display_width() {
        assert_eq!(visible_len("日本語"), 6);
        assert_eq!(pad("日本語", 8), "日本語  ");
    }

    #[test]
    fn a_table_lines_up_its_columns() {
        let rows = vec![
            vec!["steam".to_string(), "4".to_string(), "outdated".to_string()],
            vec!["retroarch".to_string(), "20".to_string(), "x".to_string()],
        ];
        let table = table(&["LAUNCHER", "GAMES", "STATE"], &rows);
        let lines: Vec<&str> = table.lines().collect();
        assert_eq!(lines[0].find("GAMES"), lines[1].find('4'));
        assert_eq!(lines[1].find('4'), lines[2].find("20"));
    }
}
