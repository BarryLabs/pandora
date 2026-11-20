//! Colors for each role the screens use.
//!
//! The colors themselves live in `pandora-core`, so the terminal interface and
//! the graphical one look the same.

use pandora_core::theme::{Palette as CorePalette, ThemeName};
use ratatui::style::Color;

/// Colors for each role the screens use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Body text and hints.
    pub text: Color,
    /// Panel borders.
    pub border: Color,
    /// Titles, selected items, and popup borders.
    pub accent: Color,
    /// A second accent for positive states and secondary highlights.
    pub accent_alt: Color,
    /// The header.
    pub highlight: Color,
    /// Background behind the selected item.
    pub highlight_bg: Color,
    /// Success messages.
    pub success: Color,
    /// Error messages.
    pub error: Color,
}

impl From<CorePalette> for Palette {
    fn from(palette: CorePalette) -> Self {
        Self {
            text: color(palette.text),
            border: color(palette.border),
            accent: color(palette.accent),
            accent_alt: color(palette.accent_alt),
            highlight: color(palette.highlight),
            highlight_bg: color(palette.highlight_bg),
            success: color(palette.success),
            error: color(palette.error),
        }
    }
}

impl Palette {
    /// The palette for a theme.
    #[must_use]
    pub const fn of(palette: CorePalette) -> Self {
        Self {
            text: color(palette.text),
            border: color(palette.border),
            accent: color(palette.accent),
            accent_alt: color(palette.accent_alt),
            highlight: color(palette.highlight),
            highlight_bg: color(palette.highlight_bg),
            success: color(palette.success),
            error: color(palette.error),
        }
    }
}

/// A color for the terminal.
const fn color(rgb: pandora_core::theme::Rgb) -> Color {
    Color::Rgb(rgb.r, rgb.g, rgb.b)
}

impl Palette {
    /// The palette used when colour is turned off.
    ///
    /// Everything is the terminal's own colour, so the interface still reads
    /// well without any colour at all.
    #[must_use]
    pub const fn plain() -> Self {
        Self {
            text: Color::Reset,
            border: Color::Reset,
            accent: Color::Reset,
            accent_alt: Color::Reset,
            highlight: Color::Reset,
            highlight_bg: Color::Reset,
            success: Color::Reset,
            error: Color::Reset,
        }
    }
}

/// The colors for a theme.
#[must_use]
pub const fn palette(theme: ThemeName) -> Palette {
    Palette::of(theme.palette())
}

/// The palette to use, taking the settings into account.
#[must_use]
pub const fn palette_for(theme: ThemeName, no_color: bool) -> Palette {
    if no_color {
        Palette::plain()
    } else {
        palette(theme)
    }
}
