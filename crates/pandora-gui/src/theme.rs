//! The colors the graphical interface uses.
//!
//! # Pandora's Box
//!
//! The window is the inside of a box: dark, and deep, with the light coming
//! from somewhere inside it. Everything that matters has that light on it.
//!
//! Each theme is a different light in the same box. The accents come from
//! `pandora-core`, so the window and the terminal interface are the same
//! program; the surfaces are the window's own, because a terminal has a
//! background of its own and a window does not.

use egui::{Color32, Stroke};
use pandora_core::theme::ThemeName;

/// The colors of one theme, as the window sees them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// The inside of the box.
    pub background: Color32,
    /// A panel, like a tray in the box.
    pub surface: Color32,
    /// A panel on top of a panel.
    pub raised: Color32,
    /// A line between things.
    pub border: Color32,
    /// The light. It comes out of the box.
    pub glow: Color32,
    /// The second light, for the cool things.
    pub accent_alt: Color32,
    /// The warmest light, for the heading.
    pub highlight: Color32,
    /// The light of something that is picked.
    pub selected: Color32,
    /// Body text.
    pub text: Color32,
    /// Text that is not important.
    pub muted: Color32,
    /// Everything is fine.
    pub success: Color32,
    /// Something needs doing.
    pub warning: Color32,
    /// Something is wrong.
    pub error: Color32,
}

impl Palette {
    /// The colors for a theme.
    #[must_use]
    pub const fn of(theme: ThemeName) -> Self {
        match theme {
            ThemeName::Pastel => Self {
                background: Color32::from_rgb(22, 18, 28),
                surface: Color32::from_rgb(30, 26, 38),
                raised: Color32::from_rgb(39, 34, 49),
                border: Color32::from_rgb(58, 49, 72),
                glow: Color32::from_rgb(255, 183, 178),
                accent_alt: Color32::from_rgb(181, 234, 215),
                highlight: Color32::from_rgb(255, 158, 170),
                selected: Color32::from_rgb(48, 38, 60),
                text: Color32::from_rgb(230, 223, 240),
                muted: Color32::from_rgb(154, 146, 171),
                success: Color32::from_rgb(150, 255, 180),
                warning: Color32::from_rgb(255, 196, 92),
                error: Color32::from_rgb(255, 120, 120),
            },
            ThemeName::Dracula => Self {
                background: Color32::from_rgb(30, 31, 41),
                surface: Color32::from_rgb(40, 42, 54),
                raised: Color32::from_rgb(52, 55, 70),
                border: Color32::from_rgb(68, 71, 90),
                glow: Color32::from_rgb(255, 121, 198),
                accent_alt: Color32::from_rgb(139, 233, 253),
                highlight: Color32::from_rgb(189, 147, 249),
                selected: Color32::from_rgb(68, 54, 86),
                text: Color32::from_rgb(248, 248, 242),
                muted: Color32::from_rgb(150, 164, 210),
                success: Color32::from_rgb(80, 250, 123),
                warning: Color32::from_rgb(241, 250, 140),
                error: Color32::from_rgb(255, 85, 85),
            },
            ThemeName::CatppuccinMocha => Self {
                background: Color32::from_rgb(30, 30, 46),
                surface: Color32::from_rgb(37, 37, 56),
                raised: Color32::from_rgb(49, 50, 68),
                border: Color32::from_rgb(69, 71, 90),
                glow: Color32::from_rgb(245, 194, 231),
                accent_alt: Color32::from_rgb(148, 226, 213),
                highlight: Color32::from_rgb(137, 180, 250),
                selected: Color32::from_rgb(49, 44, 66),
                text: Color32::from_rgb(205, 214, 244),
                muted: Color32::from_rgb(147, 154, 186),
                success: Color32::from_rgb(166, 227, 161),
                warning: Color32::from_rgb(249, 226, 175),
                error: Color32::from_rgb(243, 139, 168),
            },
        }
    }

    /// The line around the box, with the light on it.
    #[must_use]
    pub fn box_stroke(&self) -> Stroke {
        Stroke::new(1.0, self.glow.gamma_multiply(0.35))
    }

    /// The light that comes off something that is picked.
    #[must_use]
    pub fn glow_shadow(&self) -> egui::epaint::Shadow {
        egui::epaint::Shadow {
            offset: [0, 2],
            blur: 14,
            spread: 0,
            color: self.glow.gamma_multiply(0.35),
        }
    }

    /// The light that comes off something that is worth looking at.
    #[must_use]
    pub const fn soft_shadow(&self) -> egui::epaint::Shadow {
        egui::epaint::Shadow {
            offset: [0, 1],
            blur: 8,
            spread: 0,
            color: Color32::from_black_alpha(90),
        }
    }
}

/// The WCAG relative luminance of a color, from its sRGB channels.
#[must_use]
pub fn luminance(color: Color32) -> f32 {
    let channel = |value: u8| {
        let linear = f32::from(value) / 255.0;
        if linear <= 0.040_45 {
            linear / 12.92
        } else {
            (linear + 0.055).mul_add(1.0 / 1.055, 0.0).powf(2.4)
        }
    };

    0.715_2f32.mul_add(
        channel(color.g()),
        0.072_2f32.mul_add(channel(color.b()), 0.212_6 * channel(color.r())),
    )
}

/// The contrast ratio between two colors, from 1 to 21.
///
/// Small text needs at least 4.5 on every surface it is drawn on.
#[must_use]
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (light, dark) = if luminance(a) >= luminance(b) {
        (luminance(a), luminance(b))
    } else {
        (luminance(b), luminance(a))
    };
    (light + 0.05) / (dark + 0.05)
}

#[cfg(test)]
mod tests {
    use super::{Palette, contrast};
    use pandora_core::theme::ThemeName;

    #[test]
    fn muted_text_is_readable_on_every_surface() {
        for theme in ThemeName::ALL {
            let palette = Palette::of(theme);
            for surface in [palette.background, palette.surface, palette.raised] {
                assert!(
                    contrast(palette.muted, surface) >= 4.5,
                    "{theme:?} muted text on {surface:?} is only {:.2}:1",
                    contrast(palette.muted, surface)
                );
            }
        }
    }

    #[test]
    fn body_text_and_buttons_have_strong_contrast() {
        for theme in ThemeName::ALL {
            let palette = Palette::of(theme);
            assert!(contrast(palette.text, palette.surface) >= 7.0);
            assert!(contrast(palette.background, palette.glow) >= 4.5);
        }
    }
}
