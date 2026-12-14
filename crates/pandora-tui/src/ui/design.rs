//! Shared visual tokens and styles for the terminal screens.
//!
//! Every panel, list, and popup is built from the same small set of styles, so
//! the interface reads as one design instead of a collection of screens.

use crate::theme::{Palette, Role};
use ratatui::{
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, Padding},
};

/// The highlight symbol shown beside the selected entry of a list.
pub const CURSOR: &str = "▸ ";
/// The glyph shown beside a game that needs attention.
pub const ATTENTION: &str = "•";
/// The glyph for a locked (encrypted) backup.
pub const LOCKED: &str = "▣";
/// The glyph for a plain backup.
pub const PLAIN: &str = "▢";
/// The filled part of the coverage gauge.
pub const BAR_FULL: char = '█';
/// The empty part of the coverage gauge.
pub const BAR_EMPTY: char = '░';
/// Quarter marks drawn over the coverage gauge.
pub const BAR_TICK: char = '┆';
/// The character used to mask a password.
pub const MASK: char = '●';

/// Room taken by a panel's borders and horizontal padding.
pub const PANEL_INSET: u16 = 4;

/// How many cells are usable inside a panel of this width.
#[must_use]
pub fn inner_width(area_width: u16) -> usize {
    usize::from(area_width.saturating_sub(PANEL_INSET + 2))
}

/// Split a width in the golden ratio (8:13, a Fibonacci approximation).
///
/// The larger part goes first, for the primary panel.
#[must_use]
pub const fn split_golden(width: u16) -> (u16, u16) {
    if width < 3 {
        return (width, 0);
    }
    let secondary = width * 5 / 13;
    (width - secondary, secondary)
}

/// Ordinary body text.
#[must_use]
pub fn body(pal: Palette) -> Style {
    Style::default().fg(pal.text_color(Role::Text))
}

/// Quiet hints and secondary labels.
#[must_use]
pub fn muted(pal: Palette) -> Style {
    Style::default().fg(pal.text_color(Role::Muted))
}

/// Bold text in one of the accent roles.
#[must_use]
pub fn emphasis(pal: Palette, role: Role) -> Style {
    Style::default()
        .fg(pal.text_color(role))
        .add_modifier(Modifier::BOLD)
}

/// The style of a highlighted row, with at least 4.5:1 contrast on every theme.
#[must_use]
pub fn selected(pal: Palette) -> Style {
    Style::default()
        .fg(pal.text)
        .bg(pal.highlight_bg)
        .add_modifier(Modifier::BOLD)
}

/// A rounded panel with a title and one column of breathing room.
#[must_use]
pub fn panel<'a>(pal: Palette, title: impl Into<Line<'a>>) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(pal.border))
        .title(title.into())
        .title_style(emphasis(pal, Role::Highlight))
        .padding(Padding::horizontal(1))
}

/// A popup border, tinted by the role of its message.
#[must_use]
pub fn popup<'a>(pal: Palette, title: impl Into<Line<'a>>, role: Role) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(pal.text_color(role)))
        .title(title.into())
        .title_alignment(ratatui::layout::Alignment::Center)
        .title_style(emphasis(pal, role))
        .padding(Padding::uniform(1))
}

#[cfg(test)]
mod tests {
    use super::{BAR_EMPTY, BAR_FULL, CURSOR, MASK, split_golden};

    #[test]
    fn golden_split_keeps_both_sides_usable() {
        for width in 0..=120 {
            let (left, right) = split_golden(width);
            assert_eq!(left + right, width);
            assert!(left >= right, "the main panel should get more space");
            if width >= 3 {
                assert!(
                    (f32::from(left) / f32::from(width) - 8.0 / 13.0).abs()
                        <= 1.0 / f32::from(width)
                );
            }
        }
    }

    #[test]
    fn glyphs_are_single_cells() {
        for glyph in [CURSOR.trim(), "▣", "▢", "•"] {
            assert_eq!(unicode_width::UnicodeWidthStr::width(glyph), 1);
        }
        assert_eq!(unicode_width::UnicodeWidthChar::width(BAR_FULL), Some(1));
        assert_eq!(unicode_width::UnicodeWidthChar::width(BAR_EMPTY), Some(1));
        assert_eq!(unicode_width::UnicodeWidthChar::width(MASK), Some(1));
    }
}
