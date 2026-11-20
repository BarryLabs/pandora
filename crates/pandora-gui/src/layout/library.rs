//! The library shape: the games as a grid of cards.

use super::helpers::{counts, human_size, panel, whole};
use super::table::status_colour;
use super::{Align, App, CornerRadius, Layout, RichText, Row, Status, Stroke};

impl App {
    /// The library shape: launchers on the left, the games in the middle, and
    /// the game itself on the right.
    #[allow(clippy::too_many_lines)]
    pub(super) fn draw_library_shape(&mut self, ui: &mut egui::Ui, area: egui::Rect) {
        // The three parts get the room they need: a narrow list of launchers,
        // the games, and the game that is picked. When there is not enough
        // room, the parts are left out rather than squeezed.
        let wide = area.width() >= 900.0;
        let middle = area.width() >= 560.0;

        let sidebar_width = if wide { 170.0 } else { 150.0 };
        let detail_width = 280.0;
        let gap = 12.0;

        let show_sidebar = middle;
        let show_detail = wide;

        let sidebar = egui::Rect::from_min_size(area.min, egui::vec2(sidebar_width, area.height()));

        let games_left = if show_sidebar {
            sidebar.max.x + gap
        } else {
            area.min.x
        };

        let games_right = if show_detail {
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

        {
            let palette = self.palette;
            let counts = counts(&self.rows);
            let needs = self
                .rows
                .iter()
                .filter(|r| r.status == Status::Missing)
                .count();

            if show_sidebar {
                ui.scope_builder(egui::UiBuilder::new().max_rect(sidebar), |ui| {
                    panel(&palette, ui, "Library", |ui| {
                        ui.label(
                            RichText::new("All games")
                                .color(palette.glow)
                                .size(13.0)
                                .strong(),
                        );
                        ui.add_space(8.0);

                        for (launcher, (total, covered)) in &counts {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(launcher).color(palette.text).size(13.0));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{covered}/{total}"))
                                            .color(palette.accent_alt)
                                            .size(11.0),
                                    );
                                });
                            });
                            ui.add_space(3.0);
                        }

                        ui.add_space(14.0);
                        ui.label(RichText::new("Backups").color(palette.muted).size(11.0));
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!("{needs} need a backup"))
                                .color(palette.warning)
                                .size(13.0),
                        );
                    });
                });
            }
        }

        // The games, as cards.
        {
            let palette = self.palette;
            let selected = self.selected;
            let picked: Vec<(usize, Row)> = self
                .filtered
                .iter()
                .enumerate()
                .filter_map(|(index, row_index)| {
                    self.rows.get(*row_index).map(|row| (index, row.clone()))
                })
                .collect();

            ui.scope_builder(egui::UiBuilder::new().max_rect(games), |ui| {
                // The cards are laid out in rows, so only the rows that are on
                // the screen are made. With a few hundred games, making them
                // all every frame would cost more than the rest of the window
                // put together.
                let card_width = (games.width() / 3.0).clamp(120.0, 160.0);
                let card_height = 76.0;
                let per_row = whole((games.width() / (card_width + 12.0)).max(1.0)).max(1);

                let cards: Vec<Vec<(usize, Row)>> = picked
                    .chunks(per_row)
                    .map(<[(usize, Row)]>::to_vec)
                    .collect();

                egui::ScrollArea::vertical().show_rows(
                    ui,
                    card_height + 8.0,
                    cards.len(),
                    |ui, range| {
                        for chunk in &cards[range] {
                            ui.horizontal(|ui| {
                                for (index, row) in chunk {
                                    let is_picked = *index == selected;
                                    let colour = status_colour(&palette, row.status);

                                    let mut frame = egui::Frame::new()
                                        .fill(if is_picked {
                                            palette.raised
                                        } else {
                                            palette.surface
                                        })
                                        .stroke(Stroke::new(
                                            1.0,
                                            if is_picked {
                                                palette.glow
                                            } else {
                                                palette.border
                                            },
                                        ))
                                        .corner_radius(CornerRadius::same(8))
                                        .inner_margin(10.0);

                                    if is_picked {
                                        frame = frame.shadow(palette.glow_shadow());
                                    }

                                    let response = frame.show(ui, |ui| {
                                        // The card holds its details in a column, whatever the row around it is doing.
                                        ui.vertical(|ui| {
                                            ui.set_height(card_height - 20.0);
                                            ui.set_min_width(card_width - 24.0);
                                            ui.label(
                                                RichText::new(&row.name)
                                                    .color(palette.text)
                                                    .size(13.0)
                                                    .strong(),
                                            );
                                            ui.add_space(4.0);
                                            ui.label(
                                                RichText::new(format!("{} saves", row.saves))
                                                    .color(palette.muted)
                                                    .size(11.0),
                                            );
                                            ui.add_space(2.0);
                                            ui.label(
                                                RichText::new(human_size(row.size))
                                                    .color(palette.muted)
                                                    .size(11.0),
                                            );
                                            ui.add_space(6.0);
                                            ui.label(RichText::new("●").color(colour).size(9.0));
                                        });
                                    });

                                    if ui.rect_contains_pointer(response.response.rect) {
                                        self.selected = *index;
                                    }

                                    ui.add_space(12.0);
                                }
                            });
                        }
                    },
                );
            });
        }

        // The game that is picked.
        if show_detail {
            let palette = self.palette;
            let row = self
                .filtered
                .get(self.selected)
                .and_then(|index| self.rows.get(*index))
                .cloned();

            ui.scope_builder(egui::UiBuilder::new().max_rect(detail), |ui| {
                panel(&palette, ui, "Selected", |ui| {
                    let Some(row) = row else {
                        return;
                    };

                    ui.label(
                        RichText::new(&row.name)
                            .color(palette.text)
                            .size(20.0)
                            .strong(),
                    );
                    ui.add_space(2.0);
                    ui.label(RichText::new(&row.launcher).color(palette.muted).size(12.0));
                    ui.add_space(14.0);

                    ui.label(
                        RichText::new(row.status.label())
                            .color(status_colour(&palette, row.status))
                            .size(13.0),
                    );
                    ui.add_space(10.0);

                    ui.label(
                        RichText::new(format!("{} save files", row.saves))
                            .color(palette.text)
                            .size(13.0),
                    );
                    ui.label(
                        RichText::new(human_size(row.size))
                            .color(palette.text)
                            .size(13.0),
                    );

                    match &row.last_backup {
                        Some(when) => {
                            ui.label(
                                RichText::new(format!("Last backup {when}"))
                                    .color(palette.text)
                                    .size(13.0),
                            );
                        }
                        None => {
                            ui.label(
                                RichText::new("Never backed up")
                                    .color(palette.error)
                                    .size(13.0),
                            );
                        }
                    }

                    ui.add_space(18.0);

                    let button = egui::Button::new(
                        RichText::new("Back up now")
                            .color(palette.background)
                            .size(13.0),
                    )
                    .fill(palette.glow)
                    .corner_radius(CornerRadius::same(6));

                    if ui.add(button).clicked() {
                        self.backup_selected();
                    }

                    // Restoring is in the bar above, which works on this game too.
                });
            });
        }
    }

    // ------------------------------------------------------------------- table
}
