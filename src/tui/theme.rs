//! Color themes for the TUI.
//!
//! A theme is a [`Palette`] of named color roles. The screens use the roles, not
//! raw colors, so a new theme only needs a new palette.

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

/// The themes Pandora ships with. The name is what `ui.theme` holds in the
/// config file (for example `theme = "dracula"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeName {
    /// The original soft pastel look.
    #[default]
    Pastel,
    /// Dracula (https://draculatheme.com/spec).
    Dracula,
    /// Catppuccin Mocha (https://github.com/catppuccin/palette).
    CatppuccinMocha,
}

impl ThemeName {
    /// Every theme, in the order the TUI cycles through them.
    pub const ALL: [ThemeName; 3] = [
        ThemeName::Pastel,
        ThemeName::Dracula,
        ThemeName::CatppuccinMocha,
    ];

    /// Human-readable name.
    pub fn label(self) -> &'static str {
        match self {
            ThemeName::Pastel => "Pastel",
            ThemeName::Dracula => "Dracula",
            ThemeName::CatppuccinMocha => "Catppuccin Mocha",
        }
    }

    /// The next theme in [`ThemeName::ALL`], wrapping around.
    pub fn next(self) -> ThemeName {
        let index = Self::ALL.iter().position(|t| *t == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    /// The colors for this theme.
    pub fn palette(self) -> Palette {
        match self {
            ThemeName::Pastel => Palette {
                text: Color::Rgb(100, 100, 120),
                border: Color::Rgb(221, 198, 255),
                accent: Color::Rgb(255, 183, 178),
                accent_alt: Color::Rgb(181, 234, 215),
                highlight: Color::Rgb(255, 158, 170),
                highlight_bg: Color::Rgb(255, 253, 208),
                success: Color::Rgb(150, 255, 180),
                error: Color::Rgb(255, 150, 150),
            },
            ThemeName::Dracula => Palette {
                text: Color::Rgb(0xf8, 0xf8, 0xf2),
                border: Color::Rgb(0xbd, 0x93, 0xf9),
                accent: Color::Rgb(0xff, 0x79, 0xc6),
                accent_alt: Color::Rgb(0x8b, 0xe9, 0xfd),
                highlight: Color::Rgb(0xff, 0xb8, 0x6c),
                highlight_bg: Color::Rgb(0x44, 0x47, 0x5a),
                success: Color::Rgb(0x50, 0xfa, 0x7b),
                error: Color::Rgb(0xff, 0x55, 0x55),
            },
            ThemeName::CatppuccinMocha => Palette {
                text: Color::Rgb(0xcd, 0xd6, 0xf4),
                border: Color::Rgb(0xb4, 0xbe, 0xfe),
                accent: Color::Rgb(0xf5, 0xc2, 0xe7),
                accent_alt: Color::Rgb(0x94, 0xe2, 0xd5),
                highlight: Color::Rgb(0x89, 0xb4, 0xfa),
                highlight_bg: Color::Rgb(0x31, 0x32, 0x44),
                success: Color::Rgb(0xa6, 0xe3, 0xa1),
                error: Color::Rgb(0xf3, 0x8b, 0xa8),
            },
        }
    }
}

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
