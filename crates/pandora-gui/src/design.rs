//! The geometry of the window, in one place.
//!
//! Every gap, radius and type size comes from a single 4-point grid, and type
//! sizes step by a major third (1.25) rounded to whole points. Radii step by
//! the same unit as the gaps around them, so a panel nested inside the box
//! always feels like it belongs to it. The two columns of the dashboard split
//! by the golden ratio, which keeps the longer list wider without making the
//! shorter one cramped.
//!
//! Keeping the numbers together means a change to the rhythm of the window is
//! one edit, not a search through every shape.

/// The base of the spacing grid, in points.
pub const UNIT: f32 = 4.0;
/// The same unit, as a whole number of points for corner radii.
const UNIT_U8: u8 = 4;

/// A hairline gap, for things that belong closely together.
pub const SPACE_XS: f32 = UNIT;
/// A small gap, between a label and its value.
pub const SPACE_SM: f32 = UNIT * 2.0;
/// The normal gap, between controls and panels.
pub const SPACE_MD: f32 = UNIT * 3.0;
/// A generous gap, between sections.
pub const SPACE_LG: f32 = UNIT * 4.0;
/// The space inside the box.
pub const SPACE_XL: f32 = UNIT * 6.0;

/// The radius of a button or a small badge.
pub const RADIUS_SM: u8 = 6;
/// The radius of a card or a panel.
pub const RADIUS_MD: u8 = RADIUS_SM + UNIT_U8;
/// The radius of the outer box.
pub const RADIUS_LG: u8 = RADIUS_MD + UNIT_U8;

/// 11 pt: captions, column headings and fine print.
pub const TYPE_CAPTION: f32 = 11.0;
/// 13.75 pt rounded: body text and row labels.
pub const TYPE_BODY: f32 = 14.0;
/// 17.2 pt rounded: subheadings and card titles.
pub const TYPE_SUBHEAD: f32 = 18.0;
/// 21.5 pt rounded: the title of a selected game.
pub const TYPE_TITLE: f32 = 22.0;
/// 26.8 pt rounded: the wordmark and dashboard figures.
pub const TYPE_DISPLAY: f32 = 26.0;

use crate::theme::Palette;
use egui::{CornerRadius, RichText, Stroke};

/// The button that does the main thing in a view.
pub fn primary_button<'a>(palette: &Palette, label: &'a str) -> egui::Button<'a> {
    egui::Button::new(
        RichText::new(label)
            .color(palette.background)
            .size(TYPE_BODY)
            .strong(),
    )
    .fill(palette.glow)
    .stroke(Stroke::new(1.0, palette.glow))
    .corner_radius(CornerRadius::same(RADIUS_SM))
}

/// The button that does the secondary thing in a view.
pub fn secondary_button<'a>(palette: &Palette, label: &'a str) -> egui::Button<'a> {
    egui::Button::new(RichText::new(label).color(palette.text).size(TYPE_BODY))
        .fill(palette.raised)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(RADIUS_SM))
}

/// The golden ratio, (1 + sqrt(5)) / 2.
#[allow(clippy::approx_constant)]
pub const PHI: f32 = 1.618_034;
/// 1 / phi, the share of the wider column.
pub const PHI_INV: f32 = PHI - 1.0;

/// Split `width` into two columns, leaving `gap` between them.
///
/// The wider column takes `1 / phi` of the room that is left; the other takes
/// the rest. Both are zero if there is no room to split.
#[must_use]
pub const fn split_phi(width: f32, gap: f32) -> (f32, f32) {
    let room = width - gap;
    if room <= 0.0 {
        return (0.0, 0.0);
    }
    let major = room * PHI_INV;
    (major, room - major)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_space_is_on_the_grid() {
        for space in [SPACE_XS, SPACE_SM, SPACE_MD, SPACE_LG, SPACE_XL] {
            assert!((space % UNIT).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn radii_step_with_the_gap_around_them() {
        assert_eq!(f32::from(RADIUS_MD - RADIUS_SM), UNIT);
        assert_eq!(f32::from(RADIUS_LG - RADIUS_MD), UNIT);
    }

    #[test]
    fn type_sizes_grow_by_roughly_a_major_third() {
        let scale = [
            TYPE_CAPTION,
            TYPE_BODY,
            TYPE_SUBHEAD,
            TYPE_TITLE,
            TYPE_DISPLAY,
        ];
        for pair in scale.windows(2) {
            let ratio = pair[1] / pair[0];
            assert!((1.15..=1.35).contains(&ratio), "ratio was {ratio}");
        }
    }

    #[test]
    fn the_golden_split_adds_up_to_the_available_width() {
        let gap = SPACE_MD;
        let (wide, narrow) = split_phi(800.0, gap);
        assert!((wide + narrow + gap - 800.0).abs() < 0.001);
        assert!(wide > narrow);
        assert!((wide / (wide + narrow) - PHI_INV).abs() < 0.001);
        assert_eq!(split_phi(4.0, gap), (0.0, 0.0));
    }
}
