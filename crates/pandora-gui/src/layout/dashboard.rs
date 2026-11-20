//! The dashboard shape: the overview, with the games that need attention.

use super::helpers::{attention_row, counts, draw_coverage, human_size, panel, tile, whole};
use super::{Align, App, Layout, RichText, Row, Status};

impl App {
    /// The overview shape: the numbers on top, and what needs doing below.
    /// The overview shape: the numbers on top, and what needs doing below.
    #[allow(clippy::too_many_lines)]
    pub(super) fn draw_dashboard_shape(&self, ui: &mut egui::Ui, area: egui::Rect) {
        let palette = self.palette;

        let missing = self
            .rows
            .iter()
            .filter(|r| r.status == Status::Missing)
            .count();
        let changed = self
            .rows
            .iter()
            .filter(|r| r.status == Status::Changed)
            .count();
        let backed = self.rows.len() - missing;
        let percent = if self.rows.is_empty() {
            0
        } else {
            backed * 100 / self.rows.len()
        };
        let total: u64 = self.rows.iter().map(|r| r.size).sum();

        // The tiles share the width, so they always fit.
        // The tile's frame adds its own margin on each side.
        // Four tiles, each with its own frame and a little space between.
        let tile_width = 3.0_f32.mul_add(-8.0, 4.0_f32.mul_add(-24.0, area.width())) / 4.0;
        let tile_width = tile_width.clamp(60.0, 150.0);

        ui.horizontal_wrapped(|ui| {
            tile(
                &palette,
                ui,
                &self.rows.len().to_string(),
                "games",
                palette.glow,
                tile_width,
            );
            tile(
                &palette,
                ui,
                &backed.to_string(),
                "backed up",
                palette.accent_alt,
                tile_width,
            );
            tile(
                &palette,
                ui,
                &missing.to_string(),
                "need a backup",
                if missing == 0 {
                    palette.success
                } else {
                    palette.error
                },
                tile_width,
            );
            tile(
                &palette,
                ui,
                &human_size(total),
                "on disk",
                palette.highlight,
                tile_width,
            );
        });

        ui.add_space(14.0);
        draw_coverage(&palette, ui, percent, missing, changed);
        ui.add_space(18.0);

        // What needs doing, and what there is, in the room that is left.
        let panels = ui.available_rect_before_wrap().shrink(4.0);
        let gap = 12.0;
        let half = ((panels.width() - gap) / 2.0).max(120.0);

        let left = egui::Rect::from_min_size(panels.min, egui::vec2(half, panels.height()));
        let right = egui::Rect::from_min_max(
            egui::pos2(panels.min.x + half + gap, panels.min.y),
            egui::pos2(panels.max.x, panels.max.y),
        );

        // Only the games that fit are listed.
        // The lines that fit, never fewer than one. The value is at least 1 before
        // it is converted, so the conversion cannot go negative.
        let fits = whole(((panels.height() - 60.0) / 24.0).max(1.0)).max(1);
        let rows: Vec<Row> = self
            .rows
            .iter()
            .filter(|r| r.status != Status::Good)
            .take(fits.min(8))
            .cloned()
            .collect();
        let counts = counts(&self.rows);

        ui.scope_builder(egui::UiBuilder::new().max_rect(left), |ui| {
            panel(&palette, ui, "Needs attention", |ui| {
                let width = whole(ui.available_width());
                // Nothing to list means nothing needs doing. The coverage line
                // above already says so, so the panel stays quiet.
                for row in &rows {
                    attention_row(&palette, ui, row, width);
                }
            });
        });

        ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| {
            panel(&palette, ui, "Your library", |ui| {
                // With no games at all, say why, and what to do about it. An
                // empty box gives the user nothing to act on.
                if counts.is_empty() {
                    ui.label(
                        RichText::new("No games found yet.")
                            .color(palette.text)
                            .strong(),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "Pandora looks for saves in the usual places. To see \
                             every supported emulator and where Pandora checked, \
                             run `pandora list --all`. If yours keeps its saves \
                             somewhere else, point Pandora at them in Settings.",
                        )
                        .color(palette.muted)
                        .size(12.0),
                    );
                }
                for (launcher, (total, covered)) in counts {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(launcher).color(palette.text).size(13.0));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{covered}/{total}"))
                                    .color(palette.accent_alt)
                                    .size(12.0),
                            );
                        });
                    });
                    ui.add_space(3.0);
                }
            });
        });
    }
}
