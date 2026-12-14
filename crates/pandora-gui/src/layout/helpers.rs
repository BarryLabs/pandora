//! Helpers shared by the shapes.

use super::table::status_colour;
use super::{Align, Color32, CornerRadius, FontId, Layout, Palette, RichText, Row, Stroke};
use crate::design;
use egui::Vec2;

/// The bar that says how much is backed up.
///
/// `fill` is the eased fraction, so the bar glides to its target instead of
/// jumping when a scan finishes. Quarter marks make it read like a gauge.
pub(super) fn draw_coverage(
    palette: &Palette,
    ui: &mut egui::Ui,
    fill: f32,
    percent: usize,
    missing: usize,
    changed: usize,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Coverage")
                .color(palette.muted)
                .size(design::TYPE_BODY),
        );
        ui.add_space(design::SPACE_MD);

        let width = 280.0;
        let height = 14.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());

        let fill = fill.clamp(0.0, 1.0);
        let filled_width = width * fill;
        let track_radius = CornerRadius::same(7);
        let half_fill = (filled_width / 2.0).min(7.0);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let fill_radius = CornerRadius::same(half_fill as u8);

        ui.painter().rect_filled(rect, track_radius, palette.raised);

        if filled_width >= 1.0 {
            let filled = egui::Rect::from_min_max(
                rect.min,
                egui::pos2(rect.min.x + filled_width, rect.max.y),
            );
            ui.painter().rect_filled(filled, fill_radius, palette.glow);

            // A bright cap at the leading edge gives the bar a precise end.
            if fill < 1.0 {
                ui.painter().rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(rect.min.x + filled_width - 2.0, rect.min.y + 2.0),
                        egui::pos2(rect.min.x + filled_width, rect.max.y - 2.0),
                    ),
                    CornerRadius::same(1),
                    palette.highlight,
                );
            }
        }

        // Quarter marks, drawn over both the track and the fill.
        for mark in [0.25_f32, 0.5, 0.75] {
            let x = f32::mul_add(width, mark, rect.min.x);
            ui.painter().line_segment(
                [
                    egui::pos2(x, rect.min.y + 2.0),
                    egui::pos2(x, rect.max.y - 2.0),
                ],
                Stroke::new(1.0, palette.background.gamma_multiply(0.6)),
            );
        }

        ui.add_space(design::SPACE_MD);
        ui.label(
            RichText::new(format!("{percent}%"))
                .color(palette.highlight)
                .strong()
                .size(design::TYPE_BODY),
        );
    });

    // The note is on its own line, so it never runs off the side. It is
    // worked out from the same counts as the figure above, so the two can
    // never disagree.
    match (missing, changed) {
        (0, 0) => {
            ui.label(
                RichText::new("all backed up")
                    .color(palette.success)
                    .size(design::TYPE_BODY),
            );
        }
        (missing, changed) => {
            ui.label(
                RichText::new(attention_summary(missing, changed))
                    .color(palette.warning)
                    .size(design::TYPE_BODY),
            );
        }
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

/// A panel with a heading.
pub(super) fn panel(
    palette: &Palette,
    ui: &mut egui::Ui,
    heading: &str,
    contents: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(design::RADIUS_MD))
        .inner_margin(design::SPACE_MD)
        .show(ui, |ui| {
            ui.set_height(ui.available_height());
            ui.set_width(ui.available_width());

            ui.label(
                RichText::new(heading)
                    .color(palette.muted)
                    .size(design::TYPE_CAPTION)
                    .strong(),
            );
            ui.add_space(design::SPACE_SM);
            contents(ui);
        });
}

/// One of the numbers at the top.
pub(super) fn tile(
    palette: &Palette,
    ui: &mut egui::Ui,
    value: &str,
    label: &str,
    colour: Color32,
    width: f32,
) {
    let height = 78.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());

    ui.painter()
        .rect_filled(rect, CornerRadius::same(design::RADIUS_MD), palette.surface);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(design::RADIUS_MD),
        Stroke::new(1.0, palette.border),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink(design::SPACE_MD);
    let inner_width = inner.width();
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            // Large figures like "162.9 GB" step down a size rather than
            // spilling out of their tile.
            let display = FontId::proportional(design::TYPE_DISPLAY);
            let title = FontId::proportional(design::TYPE_TITLE);
            let (size, fitted) = if fits(ui, value, &display, inner_width) {
                (design::TYPE_DISPLAY, value.to_string())
            } else {
                (design::TYPE_TITLE, fit_text(ui, value, &title, inner_width))
            };
            ui.label(
                RichText::new(fitted)
                    .font(FontId::proportional(size))
                    .color(colour)
                    .strong(),
            );
            ui.label(
                RichText::new(label)
                    .color(palette.muted)
                    .size(design::TYPE_CAPTION),
            );
        });
    });
}

/// A byte count, as people read it.
pub(super) fn human_size(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB", "PB"];

    if size < 1024 {
        return format!("{size} B");
    }

    let mut value = size;
    let mut unit = 0usize;
    let mut remainder = 0u64;

    while value >= 1024 && unit + 1 < UNITS.len() {
        remainder = value % 1024;
        value /= 1024;
        unit += 1;
    }

    let mut tenths = ((remainder * 10) + 512) / 1024;
    // A rounded tenth of 10 carries into the next whole unit, which may in
    // turn carry again (1023 MB rounds to 1 GB, not to "1024 MB").
    if tenths >= 10 {
        value += 1;
        tenths = 0;
        if value >= 1024 && unit + 1 < UNITS.len() {
            value /= 1024;
            unit += 1;
        }
    }

    if tenths == 0 {
        format!("{value} {}", UNITS[unit])
    } else {
        format!("{value}.{tenths} {}", UNITS[unit])
    }
}

/// How tall one game that wants attention is. The line of text, and the space
/// under it, added up. The scroll area uses this to work out how many fit
/// without making them all first.
pub(super) const ATTENTION_ROW_HEIGHT: f32 = 24.0;

/// One game that wants attention.
pub(super) fn attention_row(palette: &Palette, ui: &mut egui::Ui, row: &Row) {
    let colour = status_colour(palette, row.status);
    let note = row.status.label();
    let font = FontId::proportional(design::TYPE_BODY);
    let note_font = FontId::proportional(design::TYPE_CAPTION);

    #[allow(clippy::cast_precision_loss)]
    let note_width =
        ui.fonts_mut(|fonts| fonts.glyph_width(&note_font, 'x') * note.chars().count() as f32);
    let name = fit_text(
        ui,
        &row.name,
        &font,
        ui.available_width() - note_width - 24.0,
    );

    ui.horizontal(|ui| {
        ui.label(RichText::new("▸").color(colour));
        ui.label(
            RichText::new(name)
                .color(palette.text)
                .size(design::TYPE_BODY),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(note).color(colour).size(design::TYPE_CAPTION));
        });
    });
    ui.add_space(ATTENTION_ROW_HEIGHT - 18.0);
}

/// Whether a text fits in `max_width` at `font`.
fn fits(ui: &egui::Ui, text: &str, font: &FontId, max_width: f32) -> bool {
    let mut used = 0.0;
    for ch in text.chars() {
        used += ui.fonts_mut(|fonts| fonts.glyph_width(font, ch));
        if used > max_width {
            return false;
        }
    }
    true
}

/// Cut a text to a measured width, with an ellipsis when it does not fit.
///
/// Measured against the real font, so wide and narrow glyphs both land inside
/// the column instead of relying on a count of characters.
pub(super) fn fit_text(ui: &egui::Ui, text: &str, font: &FontId, max_width: f32) -> String {
    if max_width <= 0.0 {
        return String::new();
    }

    let ellipsis_width = ui.fonts_mut(|fonts| fonts.glyph_width(font, '…'));

    if ellipsis_width > max_width {
        return String::new();
    }

    let mut used = 0.0;
    let mut end = 0;
    for (at, ch) in text.char_indices() {
        let next = ui.fonts_mut(|fonts| fonts.glyph_width(font, ch));
        if used + next + ellipsis_width > max_width {
            return format!("{}…", &text[..end]);
        }
        used += next;
        end = at + ch.len_utf8();
    }

    text.to_string()
}

/// Turn a measured size into a whole count of rows, columns or cards.
///
/// Layout sizes are small, finite and non-negative in practice. Anything else
/// (NaN, negative, or absurdly large) becomes 0, or saturates, instead of
/// producing a wild count.
#[must_use]
pub(super) fn whole(value: f32) -> usize {
    if !value.is_finite() || value <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = value.min(f32::from(u16::MAX)) as usize;
    n
}

#[cfg(test)]
mod tests {
    use super::human_size;

    #[test]
    fn a_tenth_that_rounds_up_carries_into_the_next_unit() {
        assert_eq!(human_size(1024 * 1024 + 1023 * 1024), "2 MB");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(1024 * 1024 - 1), "1 MB");
    }
}
