//! The dashboard shape: the overview, with the games that need attention.

use super::helpers::{ATTENTION_ROW_HEIGHT, attention_row, draw_coverage, human_size, panel, tile};
use super::{Align, App, Layout, Palette, RichText, Status};
use crate::design;

impl App {
    /// The overview shape: the numbers on top, and what needs doing below.
    #[allow(clippy::too_many_lines)]
    pub(super) fn draw_dashboard_shape(&self, ui: &mut egui::Ui, area: egui::Rect) {
        let palette = self.palette;
        let gap = design::SPACE_MD;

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

        draw_tiles(
            &palette,
            ui,
            area.width(),
            self.rows.len(),
            backed,
            missing,
            total,
        );

        ui.add_space(design::SPACE_LG);
        draw_coverage(
            &palette,
            ui,
            self.coverage.value(),
            percent,
            missing,
            changed,
        );
        ui.add_space(design::SPACE_XL);

        let panels = ui.available_rect_before_wrap().shrink(design::UNIT);
        let (left_width, right_width) = design::split_phi(panels.width(), gap);

        let left = egui::Rect::from_min_size(panels.min, egui::vec2(left_width, panels.height()));
        let right = egui::Rect::from_min_size(
            egui::pos2(panels.min.x + left_width + gap, panels.min.y),
            egui::vec2(right_width, panels.height()),
        );

        // Every game that needs doing, however many there are. The panel
        // scrolls, so nothing is silently left out and the list always agrees
        // with the "need a backup" number above it.
        let attention: Vec<usize> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.status != Status::Good)
            .map(|(index, _)| index)
            .collect();

        ui.scope_builder(egui::UiBuilder::new().max_rect(left), |ui| {
            panel(&palette, ui, "Needs attention", |ui| {
                if attention.is_empty() {
                    ui.label(
                        RichText::new("Nothing needs doing.")
                            .color(palette.success)
                            .size(design::TYPE_BODY),
                    );
                    return;
                }

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_rows(ui, ATTENTION_ROW_HEIGHT, attention.len(), |ui, range| {
                        for index in range {
                            attention_row(&palette, ui, &self.rows[attention[index]]);
                        }
                    });
            });
        });

        ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| {
            panel(&palette, ui, "Your library", |ui| {
                if self.summary.by_launcher.is_empty() {
                    ui.label(
                        RichText::new("No games found yet.")
                            .color(palette.text)
                            .strong(),
                    );
                    ui.add_space(design::SPACE_SM);
                    ui.label(
                        RichText::new(
                            "Pandora looks for saves in the usual places. To see \
                             every supported emulator and where Pandora checked, \
                             run `pandora list --all`. If yours keeps its saves \
                             somewhere else, point Pandora at them in Settings.",
                        )
                        .color(palette.muted)
                        .size(design::TYPE_BODY),
                    );
                }
                for (launcher, (total, covered)) in &self.summary.by_launcher {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(launcher)
                                .color(palette.text)
                                .size(design::TYPE_BODY),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{covered}/{total}"))
                                    .color(palette.accent_alt)
                                    .size(design::TYPE_BODY),
                            );
                        });
                    });
                    ui.add_space(design::SPACE_XS);
                }
            });
        });
    }
}

/// The four figures along the top, on one evenly spaced row.
fn draw_tiles(
    palette: &Palette,
    ui: &mut egui::Ui,
    width: f32,
    games: usize,
    backed: usize,
    missing: usize,
    total: u64,
) {
    let gap = design::SPACE_MD;
    let tile_width = (gap.mul_add(-3.0, width) / 4.0).max(60.0);

    ui.with_layout(
        egui::Layout::left_to_right(Align::Min).with_main_justify(false),
        |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            tile(
                palette,
                ui,
                &games.to_string(),
                "games",
                palette.glow,
                tile_width,
            );
            tile(
                palette,
                ui,
                &backed.to_string(),
                "backed up",
                palette.accent_alt,
                tile_width,
            );
            tile(
                palette,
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
                palette,
                ui,
                &human_size(total),
                "on disk",
                palette.highlight,
                tile_width,
            );
        },
    );
}
