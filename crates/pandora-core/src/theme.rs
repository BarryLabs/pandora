//! The themes Pandora ships with, and the colors in them.
//!
//! The colors live here so the terminal interface and the graphical one look
//! the same. Each interface turns them into its own color type.

use serde::{Deserialize, Serialize};

/// A theme name, as stored in the config file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeName {
    /// The original soft pastel look.
    #[default]
    Pastel,
    /// Dracula (<https://draculatheme.com/spec>).
    Dracula,
    /// Catppuccin Mocha (<https://github.com/catppuccin/palette>).
    CatppuccinMocha,
}

impl ThemeName {
    /// Every theme, in the order the interfaces cycle through them.
    pub const ALL: [Self; 3] = [Self::Pastel, Self::Dracula, Self::CatppuccinMocha];

    /// Human-readable name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pastel => "Pastel",
            Self::Dracula => "Dracula",
            Self::CatppuccinMocha => "Catppuccin Mocha",
        }
    }

    /// The name of the theme, the way it is written in the config file.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pastel => "pastel",
            Self::Dracula => "dracula",
            Self::CatppuccinMocha => "catppuccin-mocha",
        }
    }

    /// The next theme in [`ThemeName::ALL`], wrapping around.
    #[must_use]
    pub fn next(self) -> Self {
        let index = Self::ALL.iter().position(|t| *t == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    /// The colors of this theme.
    #[must_use]
    pub const fn palette(self) -> Palette {
        match self {
            Self::Pastel => Palette {
                text: Rgb::new(100, 100, 120),
                border: Rgb::new(221, 198, 255),
                accent: Rgb::new(255, 183, 178),
                accent_alt: Rgb::new(181, 234, 215),
                highlight: Rgb::new(255, 158, 170),
                highlight_bg: Rgb::new(255, 253, 208),
                success: Rgb::new(150, 255, 180),
                error: Rgb::new(255, 150, 150),
            },
            Self::Dracula => Palette {
                text: Rgb::new(0xf8, 0xf8, 0xf2),
                border: Rgb::new(0xbd, 0x93, 0xf9),
                accent: Rgb::new(0xff, 0x79, 0xc6),
                accent_alt: Rgb::new(0x8b, 0xe9, 0xfd),
                highlight: Rgb::new(0xff, 0xb8, 0x6c),
                highlight_bg: Rgb::new(0x44, 0x47, 0x5a),
                success: Rgb::new(0x50, 0xfa, 0x7b),
                error: Rgb::new(0xff, 0x55, 0x55),
            },
            Self::CatppuccinMocha => Palette {
                text: Rgb::new(0xcd, 0xd6, 0xf4),
                border: Rgb::new(0xb4, 0xbe, 0xfe),
                accent: Rgb::new(0xf5, 0xc2, 0xe7),
                accent_alt: Rgb::new(0x94, 0xe2, 0xd5),
                highlight: Rgb::new(0x89, 0xb4, 0xfa),
                highlight_bg: Rgb::new(0x31, 0x32, 0x44),
                success: Rgb::new(0xa6, 0xe3, 0xa1),
                error: Rgb::new(0xf3, 0x8b, 0xa8),
            },
        }
    }
}

/// A color, as red, green and blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// The red part.
    pub r: u8,
    /// The green part.
    pub g: u8,
    /// The blue part.
    pub b: u8,
}

impl Rgb {
    /// A color from its parts.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// The color as a number, the way a graphical interface wants it.
    #[must_use]
    pub const fn to_hex(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }
}

/// The colors each part of an interface uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Body text and hints.
    pub text: Rgb,
    /// Panel borders.
    pub border: Rgb,
    /// Titles, selected items, and popup borders.
    pub accent: Rgb,
    /// A second accent for positive states and secondary highlights.
    pub accent_alt: Rgb,
    /// The header.
    pub highlight: Rgb,
    /// Background behind the selected item.
    pub highlight_bg: Rgb,
    /// Success messages.
    pub success: Rgb,
    /// Error messages.
    pub error: Rgb,
}
