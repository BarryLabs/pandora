//! Colors for each role the screens use, with contrast-aware text colors.
//!
//! The base colors live in `pandora-core`, so the terminal interface and the
//! graphical one look the same. Small text needs colors that stay readable on
//! the terminal's background; the pastel theme is meant for a light terminal,
//! so its accents are darkened when used as text.

use pandora_core::theme::{Palette as CorePalette, Rgb, ThemeName};
use ratatui::style::Color;

/// Colors for each role the screens use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Which theme these colors came from.
    pub theme: ThemeName,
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

/// A job a color has to do, so text can be darkened when needed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Ordinary body text.
    Text,
    /// Quiet hints and secondary labels.
    Muted,
    /// The primary accent.
    Accent,
    /// The secondary accent.
    AccentAlt,
    /// The header and emphasis.
    Highlight,
    /// A good state.
    Success,
    /// A bad state.
    Error,
}

impl Palette {
    /// The palette for a theme.
    #[must_use]
    pub const fn of(theme: ThemeName) -> Self {
        let CorePalette {
            text,
            border,
            accent,
            accent_alt,
            highlight,
            highlight_bg,
            success,
            error,
        } = theme.palette();
        Self {
            theme,
            text: color(text),
            border: color(border),
            accent: color(accent),
            accent_alt: color(accent_alt),
            highlight: color(highlight),
            highlight_bg: color(highlight_bg),
            success: color(success),
            error: color(error),
        }
    }

    /// A color for text in this role, readable on the terminal background.
    ///
    /// The pastel accents are soft enough for borders and gauge fills, but too
    /// light for small characters on a light terminal; their text counterparts
    /// are darkened to at least 4.5:1 contrast.
    #[must_use]
    pub fn text_color(self, role: Role) -> Color {
        if self.text == Color::Reset || !matches!(self.theme, ThemeName::Pastel) {
            return match role {
                Role::Text | Role::Muted => self.text,
                Role::Accent => self.accent,
                Role::AccentAlt => self.accent_alt,
                Role::Highlight => self.highlight,
                Role::Success => self.success,
                Role::Error => self.error,
            };
        }

        match role {
            Role::Text | Role::Muted => Color::Rgb(100, 100, 120),
            Role::Accent => Color::Rgb(178, 72, 86),
            Role::AccentAlt => Color::Rgb(40, 124, 104),
            Role::Highlight => Color::Rgb(176, 66, 86),
            Role::Success => Color::Rgb(40, 126, 78),
            Role::Error => Color::Rgb(176, 62, 62),
        }
    }

    /// The palette used when colour is turned off.
    ///
    /// Everything is the terminal's own colour, so the interface still reads
    /// well without any colour at all.
    #[must_use]
    pub const fn plain() -> Self {
        Self {
            theme: ThemeName::Pastel,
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

/// A color for the terminal.
const fn color(rgb: Rgb) -> Color {
    Color::Rgb(rgb.r, rgb.g, rgb.b)
}

/// The colors for a theme.
#[must_use]
pub const fn palette(theme: ThemeName) -> Palette {
    Palette::of(theme)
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

/// The WCAG relative luminance of a color, from its sRGB channels.
#[must_use]
pub fn luminance(color: Color) -> f32 {
    let Color::Rgb(r, g, b) = color else {
        return 0.0;
    };
    let channel = |value: u8| {
        let linear = f32::from(value) / 255.0;
        if linear <= 0.040_45 {
            linear / 12.92
        } else {
            ((linear + 0.055) / 1.055).powf(2.4)
        }
    };

    0.715_2f32.mul_add(
        channel(g),
        0.072_2f32.mul_add(channel(b), 0.212_6 * channel(r)),
    )
}

/// The contrast ratio between two colors, from 1 to 21.
///
/// Small text needs at least 4.5 on every surface it is drawn on.
#[must_use]
pub fn contrast(a: Color, b: Color) -> f32 {
    let (light, dark) = if luminance(a) >= luminance(b) {
        (luminance(a), luminance(b))
    } else {
        (luminance(b), luminance(a))
    };
    (light + 0.05) / (dark + 0.05)
}

#[cfg(test)]
mod tests {
    use super::{Palette, Role, contrast};
    use pandora_core::theme::ThemeName;
    use ratatui::style::Color;

    /// The terminal background each theme expects: light for pastel, dark otherwise.
    const fn background(theme: ThemeName) -> Color {
        match theme {
            ThemeName::Pastel => Color::Rgb(250, 248, 255),
            ThemeName::Dracula => Color::Rgb(40, 42, 54),
            ThemeName::CatppuccinMocha => Color::Rgb(30, 30, 46),
        }
    }

    #[test]
    fn every_text_role_is_readable_on_the_terminal() {
        let roles = [
            Role::Text,
            Role::Muted,
            Role::Accent,
            Role::AccentAlt,
            Role::Highlight,
            Role::Success,
            Role::Error,
        ];
        for theme in ThemeName::ALL {
            let palette = Palette::of(theme);
            let bg = background(theme);
            for role in roles {
                let fg = palette.text_color(role);
                assert!(
                    contrast(fg, bg) >= 4.5,
                    "{theme:?} {role:?} on the terminal is only {:.2}:1",
                    contrast(fg, bg)
                );
            }
        }
    }

    #[test]
    fn selected_rows_have_readable_text() {
        for theme in ThemeName::ALL {
            let palette = Palette::of(theme);
            assert!(
                contrast(palette.text, palette.highlight_bg) >= 4.5,
                "{theme:?} selected text on the highlight is only {:.2}:1",
                contrast(palette.text, palette.highlight_bg)
            );
        }
    }

    #[test]
    fn plain_palette_uses_the_terminal_color_for_every_role() {
        let palette = Palette::plain();
        for role in [
            Role::Text,
            Role::Muted,
            Role::Accent,
            Role::AccentAlt,
            Role::Highlight,
            Role::Success,
            Role::Error,
        ] {
            assert_eq!(palette.text_color(role), Color::Reset);
        }
    }
}
