//! The table shape, and the cells it is built from.

use super::helpers::{fit_text, human_size};
use super::{Align, App, Color32, CornerRadius, Layout, Palette, Status, Stroke};
use crate::design;
use crate::row::Row;
use egui::{Align2, FontId, Vec2};

/// The widths of the columns in the table.
#[derive(Clone, Copy)]
pub(super) struct Columns {
    game: f32,
    launcher: f32,
    saves: f32,
    size: f32,
    backup: f32,
    status: f32,
}

impl Columns {
    /// The columns for a table that is `width` wide.
    fn for_width(width: f32) -> Self {
        let narrow = width < 900.0;

        let launcher = if narrow { 78.0 } else { 96.0 };
        let saves = if narrow { 48.0 } else { 56.0 };
        let size = if narrow { 72.0 } else { 84.0 };
        let backup = if narrow { 104.0 } else { 128.0 };
        let status = if narrow { 88.0 } else { 96.0 };

        let fixed = launcher + saves + size + backup + status;
        let game = (width - fixed - design::SPACE_MD).max(90.0);

        Self {
            game,
            launcher,
            saves,
            size,
            backup,
            status,
        }
    }
}

/// A piece of text in the table.
pub(super) struct Cell {
    text: String,
    colour: Color32,
    size: f32,
    width: f32,
    align: Align2,
}

impl Cell {
    /// A piece of text in a column.
    fn new(text: impl Into<String>, colour: Color32, size: f32, width: f32) -> Self {
        Self {
            text: text.into(),
            colour,
            size,
            width,
            align: Align2::LEFT_CENTER,
        }
    }

    /// The same cell, aligned against the right edge of its column.
    const fn right(mut self) -> Self {
        self.align = Align2::RIGHT_CENTER;
        self
    }
}

/// A line of the table.
pub(super) type Cells = [Cell; 6];

/// Draw a line of the table.
///
/// The text is drawn by hand, and cut to the measured width of its column, so
/// the columns line up and a long game name never bleeds into the next one.
/// The heading and the rows both go through here, so they always do.
pub(super) fn table_line(ui: &mut egui::Ui, cells: Cells, height: f32) {
    ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        for cell in cells {
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(cell.width, height), egui::Sense::hover());

            let font = FontId::proportional(cell.size);
            let text = fit_text(ui, &cell.text, &font, cell.width - design::SPACE_SM);
            let pos = if cell.align == Align2::RIGHT_CENTER {
                rect.right_center()
            } else {
                rect.left_center()
            };
            ui.painter().text(pos, cell.align, text, font, cell.colour);
        }
    });
}

/// The color of a game's status.
pub(super) const fn status_colour(palette: &Palette, status: Status) -> Color32 {
    match status {
        Status::Good => palette.success,
        Status::Changed => palette.warning,
        Status::Missing => palette.error,
    }
}

impl App {
    /// The table shape: one line per game, and the numbers in columns.
    pub(super) fn draw_table_shape(&mut self, ui: &mut egui::Ui, _area: egui::Rect) {
        let palette = self.palette;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = design::SPACE_SM;
            if ui
                .add(design::primary_button(&palette, "Back up everything"))
                .clicked()
            {
                self.back_up_all();
            }
            if ui
                .add(design::secondary_button(&palette, "Check backups"))
                .clicked()
            {
                self.verify_all();
            }
        });

        ui.add_space(design::SPACE_MD);

        let room = ui.available_rect_before_wrap();
        let columns = Columns::for_width(room.width());

        table_line(
            ui,
            [
                Cell::new("GAME", palette.muted, design::TYPE_CAPTION, columns.game),
                Cell::new(
                    "LAUNCHER",
                    palette.muted,
                    design::TYPE_CAPTION,
                    columns.launcher,
                ),
                Cell::new("SAVES", palette.muted, design::TYPE_CAPTION, columns.saves).right(),
                Cell::new("SIZE", palette.muted, design::TYPE_CAPTION, columns.size).right(),
                Cell::new(
                    "LAST BACKUP",
                    palette.muted,
                    design::TYPE_CAPTION,
                    columns.backup,
                ),
                Cell::new(
                    "STATUS",
                    palette.muted,
                    design::TYPE_CAPTION,
                    columns.status,
                ),
            ],
            20.0,
        );

        let header_bottom = ui.cursor().top();
        ui.painter().line_segment(
            [
                egui::pos2(room.min.x, header_bottom),
                egui::pos2(room.max.x, header_bottom),
            ],
            Stroke::new(1.0, palette.border),
        );
        ui.add_space(design::SPACE_XS);

        let Self {
            palette,
            rows,
            filtered,
            selected,
            ..
        } = self;

        draw_rows(palette, rows, filtered, selected, &columns, ui);
    }
}

/// The scrollable body of the table.
fn draw_rows(
    palette: &Palette,
    rows: &[Row],
    filtered: &[usize],
    selected: &mut usize,
    columns: &Columns,
    ui: &mut egui::Ui,
) {
    let room = ui.available_rect_before_wrap();
    let row_height = 24.0;

    egui::ScrollArea::vertical()
        .max_height(room.height())
        .show_rows(ui, row_height, filtered.len(), |ui, range| {
            for index in range {
                let row = &rows[filtered[index]];
                let is_picked = index == *selected;
                let colour = status_colour(palette, row.status);

                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), row_height),
                    egui::Sense::click(),
                );
                let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

                // Highlight only this row's rectangle, never the whole
                // viewport that `show_rows` hands to its closure.
                if is_picked {
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(4), palette.selected);
                    ui.painter().rect_filled(
                        egui::Rect::from_min_max(
                            rect.min,
                            egui::pos2(rect.min.x + 3.0, rect.max.y),
                        ),
                        CornerRadius::same(1),
                        palette.glow,
                    );
                } else if response.hovered() {
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(4), palette.raised);
                }

                ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                    table_line(
                        ui,
                        [
                            Cell::new(
                                row.name.clone(),
                                palette.text,
                                design::TYPE_BODY,
                                columns.game,
                            ),
                            Cell::new(
                                row.launcher.clone(),
                                palette.muted,
                                design::TYPE_CAPTION,
                                columns.launcher,
                            ),
                            Cell::new(
                                row.saves.to_string(),
                                palette.text,
                                design::TYPE_CAPTION,
                                columns.saves,
                            )
                            .right(),
                            Cell::new(
                                human_size(row.size),
                                palette.text,
                                design::TYPE_CAPTION,
                                columns.size,
                            )
                            .right(),
                            Cell::new(
                                row.last_backup.clone().unwrap_or_else(|| "never".into()),
                                palette.muted,
                                design::TYPE_CAPTION,
                                columns.backup,
                            ),
                            Cell::new(
                                row.status.label(),
                                colour,
                                design::TYPE_CAPTION,
                                columns.status,
                            ),
                        ],
                        row_height,
                    );
                });

                if response.clicked() {
                    *selected = index;
                }
            }
        });
}
