//! The library shape: the games as a grid of cards.

use super::helpers::{fit_text, human_size, panel, whole};
use super::table::status_colour;
use super::{Align, App, CornerRadius, FontId, Layout, Palette, RichText, Row, Status, Stroke};
use crate::design;

/// The inner room a card has for its text.
const CARD_INSET: f32 = 2.0 * design::SPACE_SM;

impl App {
    /// The library shape: launchers on the left, the games in the middle, and
    /// the game itself on the right.
    pub(super) fn draw_library_shape(&mut self, ui: &mut egui::Ui, area: egui::Rect) {
        let wide = area.width() >= 900.0;
        let middle = area.width() >= 560.0;

        let sidebar_width = if wide { 180.0 } else { 160.0 };
        let detail_width = 290.0;
        let gap = design::SPACE_MD;

        let sidebar = egui::Rect::from_min_size(area.min, egui::vec2(sidebar_width, area.height()));

        let games_left = if middle {
            sidebar.max.x + gap
        } else {
            area.min.x
        };
        let games_right = if wide {
            area.max.x - detail_width - gap
        } else {
            area.max.x
        };

        let detail = egui::Rect::from_min_size(
            egui::pos2(area.max.x - detail_width, area.min.y),
            egui::vec2(detail_width, area.height()),
        );

        let games = egui::Rect::from_min_max(
            egui::pos2(games_left, area.min.y),
            egui::pos2(games_right.max(games_left + 100.0), area.max.y),
        );

        if middle {
            let palette = self.palette;
            let counts = &self.summary.by_launcher;
            ui.scope_builder(egui::UiBuilder::new().max_rect(sidebar), |ui| {
                draw_sidebar(&palette, counts, &self.rows, ui);
            });
        }

        {
            let Self {
                palette,
                rows,
                filtered,
                selected,
                ..
            } = self;
            ui.scope_builder(egui::UiBuilder::new().max_rect(games), |ui| {
                draw_cards(palette, rows, filtered, selected, ui, games);
            });
        }

        if wide {
            let row = self
                .filtered
                .get(self.selected)
                .and_then(|index| self.rows.get(*index))
                .cloned();
            ui.scope_builder(egui::UiBuilder::new().max_rect(detail), |ui| {
                self.draw_detail(row.as_ref(), ui);
            });
        }
    }

    /// The panel on the right, for the chosen game.
    fn draw_detail(&mut self, row: Option<&Row>, ui: &mut egui::Ui) {
        let palette = self.palette;
        panel(&palette, ui, "Selected", |ui| {
            let Some(row) = row else {
                ui.label(
                    RichText::new("Pick a game to see its saves.")
                        .color(palette.muted)
                        .size(design::TYPE_BODY),
                );
                return;
            };

            let name_font = FontId::proportional(design::TYPE_TITLE);
            let name = fit_text(ui, &row.name, &name_font, ui.available_width());
            ui.label(
                RichText::new(name)
                    .color(palette.text)
                    .size(design::TYPE_TITLE)
                    .strong(),
            );
            ui.add_space(design::SPACE_XS);
            ui.label(
                RichText::new(&row.launcher)
                    .color(palette.muted)
                    .size(design::TYPE_BODY),
            );
            ui.add_space(design::SPACE_LG);

            ui.label(
                RichText::new(row.status.label())
                    .color(status_colour(&palette, row.status))
                    .size(design::TYPE_BODY)
                    .strong(),
            );
            ui.add_space(design::SPACE_MD);

            ui.label(
                RichText::new(format!("{} save files", row.saves))
                    .color(palette.text)
                    .size(design::TYPE_BODY),
            );
            ui.label(
                RichText::new(human_size(row.size))
                    .color(palette.text)
                    .size(design::TYPE_BODY),
            );

            match &row.last_backup {
                Some(when) => {
                    ui.label(
                        RichText::new(format!("Last backup {when}"))
                            .color(palette.text)
                            .size(design::TYPE_BODY),
                    );
                }
                None => {
                    ui.label(
                        RichText::new("Never backed up")
                            .color(palette.error)
                            .size(design::TYPE_BODY),
                    );
                }
            }

            ui.add_space(design::SPACE_LG);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = design::SPACE_SM;
                if ui
                    .add(design::primary_button(&palette, "Back up now"))
                    .clicked()
                {
                    self.backup_selected();
                }
                if ui
                    .add(design::secondary_button(&palette, "Restore"))
                    .clicked()
                {
                    self.restore_selected();
                }
            });
        });
    }
}

/// The launcher counts on the left.
fn draw_sidebar(
    palette: &Palette,
    counts: &std::collections::BTreeMap<String, (usize, usize)>,
    rows: &[Row],
    ui: &mut egui::Ui,
) {
    let needs = rows.iter().filter(|r| r.status == Status::Missing).count();

    panel(palette, ui, "Library", |ui| {
        ui.label(
            RichText::new("All games")
                .color(palette.glow)
                .size(design::TYPE_BODY)
                .strong(),
        );
        ui.add_space(design::SPACE_SM);

        for (launcher, (total, covered)) in counts {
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
                            .size(design::TYPE_CAPTION),
                    );
                });
            });
            ui.add_space(design::SPACE_XS);
        }

        ui.add_space(design::SPACE_LG);
        ui.label(
            RichText::new("Backups")
                .color(palette.muted)
                .size(design::TYPE_CAPTION),
        );
        ui.add_space(design::SPACE_SM);
        ui.label(
            RichText::new(format!("{needs} need a backup"))
                .color(if needs == 0 {
                    palette.success
                } else {
                    palette.warning
                })
                .size(design::TYPE_BODY),
        );
    });
}

/// The grid of game cards, using one row at a time through `show_rows`.
fn draw_cards(
    palette: &Palette,
    rows: &[Row],
    filtered: &[usize],
    selected: &mut usize,
    ui: &mut egui::Ui,
    games: egui::Rect,
) {
    let gap = design::SPACE_MD;
    let card_width = (games.width() / 3.0).clamp(130.0, 180.0);
    let card_height = 84.0;
    let per_row = whole((games.width() / (card_width + gap)).max(1.0)).max(1);
    let lines = filtered.len().div_ceil(per_row);
    let name_font = FontId::proportional(design::TYPE_BODY);

    egui::ScrollArea::vertical().show_rows(ui, card_height + gap, lines, |ui, range| {
        for line in range {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for col in 0..per_row {
                    let index = line * per_row + col;
                    let Some(&row_index) = filtered.get(index) else {
                        continue;
                    };
                    let row = &rows[row_index];
                    let is_picked = index == *selected;
                    let colour = status_colour(palette, row.status);

                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(card_width, card_height),
                        egui::Sense::click(),
                    );
                    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

                    let mut frame = egui::Frame::new()
                        .fill(if is_picked || response.hovered() {
                            palette.raised
                        } else {
                            palette.surface
                        })
                        .stroke(Stroke::new(
                            1.0,
                            if is_picked {
                                palette.glow
                            } else if response.hovered() {
                                palette.glow.gamma_multiply(0.5)
                            } else {
                                palette.border
                            },
                        ))
                        .corner_radius(CornerRadius::same(design::RADIUS_MD))
                        .inner_margin(design::SPACE_SM);

                    if is_picked {
                        frame = frame.shadow(palette.glow_shadow());
                    }

                    ui.scope_builder(
                        egui::UiBuilder::new().max_rect(rect.shrink(design::SPACE_SM)),
                        |ui| {
                            frame.show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_height(card_height - CARD_INSET);
                                    ui.set_min_width(card_width - CARD_INSET);
                                    let name = fit_text(
                                        ui,
                                        &row.name,
                                        &name_font,
                                        card_width - CARD_INSET,
                                    );
                                    ui.label(
                                        RichText::new(name)
                                            .color(palette.text)
                                            .size(design::TYPE_BODY)
                                            .strong(),
                                    );
                                    ui.add_space(design::SPACE_XS);
                                    ui.label(
                                        RichText::new(format!("{} saves", row.saves))
                                            .color(palette.muted)
                                            .size(design::TYPE_CAPTION),
                                    );
                                    ui.label(
                                        RichText::new(human_size(row.size))
                                            .color(palette.muted)
                                            .size(design::TYPE_CAPTION),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
                                        ui.label(RichText::new("●").color(colour).size(9.0));
                                    });
                                });
                            });
                        },
                    );

                    // Selection follows a click, never a passing pointer, so
                    // the top-bar actions stay aimed at the chosen game.
                    if response.clicked() {
                        *selected = index;
                    }
                }
            });
        }
    });
}
