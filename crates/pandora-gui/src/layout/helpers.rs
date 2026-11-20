//! Helpers shared by the shapes.

use super::table::status_colour;
use super::{
    Align, BTreeMap, Color32, CornerRadius, FontId, Layout, Palette, RichText, Row, Status, Stroke,
};
use egui::Vec2;

/// The bar that says how much is backed up.
pub(super) fn draw_coverage(
    palette: &Palette,
    ui: &mut egui::Ui,
    percent: usize,
    missing: usize,
    changed: usize,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Coverage").color(palette.muted).size(12.0));
        ui.add_space(10.0);

        let width = 280.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 14.0), egui::Sense::hover());

        // The percentage is a small number, so the cast is safe.
        // A percentage is 0 to 100, so it fits a u16 and converts exactly.
        let filled = width * (f32::from(u16::try_from(percent).unwrap_or(100)) / 100.0);
        ui.painter()
            .rect_filled(rect, CornerRadius::same(7), palette.raised);
        ui.painter().rect_filled(
            egui::Rect::from_min_max(rect.min, egui::pos2(rect.min.x + filled, rect.max.y)),
            CornerRadius::same(7),
            palette.glow,
        );

        ui.add_space(10.0);
        ui.label(
            RichText::new(format!("{percent}%"))
                .color(palette.highlight)
                .strong()
                .size(12.0),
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
                    .size(12.0),
            );
        }
        (missing, changed) => {
            ui.label(
                RichText::new(attention_summary(missing, changed))
                    .color(palette.warning)
                    .size(12.0),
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
        .corner_radius(CornerRadius::same(10))
        .inner_margin(12.0)
        .show(ui, |ui| {
            // The panel is as big as the room it is given, so it never
            // grows past its column.
            ui.set_height(ui.available_height());
            ui.set_width(ui.available_width());

            ui.label(
                RichText::new(heading)
                    .color(palette.muted)
                    .size(11.0)
                    .strong(),
            );
            ui.add_space(8.0);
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
    egui::Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(width);
            ui.label(
                RichText::new(value)
                    .font(FontId::proportional(26.0))
                    .color(colour)
                    .strong(),
            );
            ui.label(RichText::new(label).color(palette.muted).size(11.0));
        });
}

/// A byte count, as people read it.
pub(super) fn human_size(size: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];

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

    let tenths = ((remainder * 10) + 512) / 1024;
    if tenths == 0 {
        format!("{value} {}", UNITS[unit])
    } else {
        format!("{value}.{tenths} {}", UNITS[unit])
    }
}

/// How many games each launcher has, and how many are backed up.
pub(super) fn counts(rows: &[Row]) -> BTreeMap<String, (usize, usize)> {
    let mut counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();

    for row in rows {
        let entry = counts.entry(row.launcher.clone()).or_insert((0, 0));
        entry.0 += 1;
        if row.status != Status::Missing {
            entry.1 += 1;
        }
    }

    counts
}

/// One game that wants attention.
pub(super) fn attention_row(palette: &Palette, ui: &mut egui::Ui, row: &Row, width: usize) {
    let colour = status_colour(palette, row.status);
    let note = row.status.label();

    // The name is cut to leave room for the note.
    let name = elide(&row.name, width.saturating_sub(note.chars().count() + 4));

    ui.horizontal(|ui| {
        ui.label(RichText::new("▸").color(colour));
        ui.label(RichText::new(name).color(palette.text).size(13.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(note).color(colour).size(11.0));
        });
    });
    ui.add_space(4.0);
}

/// Cut a text to a width, with a mark when it does not fit.
pub(super) fn elide(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }

    if width <= 1 {
        return "…".to_string();
    }

    let mut out: String = text.chars().take(width - 1).collect();
    out.push('…');
    out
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
    // Saturating float-to-int: the value is positive and finite here.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = value.min(f32::from(u16::MAX)) as usize;
    n
}
