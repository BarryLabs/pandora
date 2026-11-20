//! The table shape, and the cells it is built from.

use super::helpers::human_size;
use super::{Align, App, Color32, CornerRadius, Layout, Palette, RichText, Row, Status, Stroke};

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

        let launcher = if narrow { 62.0 } else { 90.0 };
        let saves = if narrow { 44.0 } else { 52.0 };
        let size = if narrow { 70.0 } else { 84.0 };
        let backup = if narrow { 96.0 } else { 124.0 };
        let status = if narrow { 84.0 } else { 92.0 };

        let fixed = launcher + saves + size + backup + status;
        let game = (width - fixed - 60.0).max(80.0);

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
}

impl Cell {
    /// A piece of text in a column.
    fn new(text: impl Into<String>, colour: Color32, size: f32, width: f32) -> Self {
        Self {
            text: text.into(),
            colour,
            size,
            width,
        }
    }
}

/// A line of the table.
pub(super) type Cells = [Cell; 6];

/// Draw a line of the table.
///
/// The text is drawn by hand, because a label is only as wide as its text and
/// the columns would not line up. The heading and the rows both go through
/// here, so they always do.
pub(super) fn table_line(ui: &mut egui::Ui, cells: Cells, height: f32) {
    // The cells sit side by side, from the left.
    ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
        for cell in cells {
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(cell.width, height), egui::Sense::hover());

            ui.painter().text(
                rect.left_center(),
                egui::Align2::LEFT_CENTER,
                cell.text,
                egui::FontId::proportional(cell.size),
                cell.colour,
            );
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

        // The buttons that go with the table. They act on every game, so they
        // sit above it rather than beside a single row.
        ui.horizontal(|ui| {
            let back_up = egui::Button::new(
                RichText::new("Back up everything")
                    .color(palette.background)
                    .size(12.0),
            )
            .fill(palette.glow)
            .corner_radius(CornerRadius::same(6));
            if ui.add(back_up).clicked() {
                self.back_up_all();
            }

            ui.add_space(8.0);

            let verify = egui::Button::new(RichText::new("Check backups").size(12.0))
                .fill(palette.raised)
                .stroke(Stroke::new(1.0, palette.border))
                .corner_radius(CornerRadius::same(6));
            if ui.add(verify).clicked() {
                self.verify_all();
            }
        });

        ui.add_space(12.0);

        // The room the table has, and the columns that fit in it.
        let room = ui.available_rect_before_wrap();
        let columns = Columns::for_width(room.width());

        // The heading.
        table_line(
            ui,
            [
                Cell::new("GAME", palette.muted, 10.0, columns.game),
                Cell::new("LAUNCHER", palette.muted, 10.0, columns.launcher),
                Cell::new("SAVES", palette.muted, 10.0, columns.saves),
                Cell::new("SIZE", palette.muted, 10.0, columns.size),
                Cell::new("LAST BACKUP", palette.muted, 10.0, columns.backup),
                Cell::new("STATUS", palette.muted, 10.0, columns.status),
            ],
            18.0,
        );

        ui.add_space(4.0);

        let selected = self.selected;
        let rows: Vec<(usize, Row)> = self
            .filtered
            .iter()
            .enumerate()
            .filter_map(|(index, row_index)| {
                self.rows.get(*row_index).map(|row| (index, row.clone()))
            })
            .collect();

        // The games, in the room that is left below the buttons.
        //
        // Only the rows that are on the screen are made. With a few hundred
        // games, making all of them every frame would cost more than the
        // rest of the window put together.
        let room = ui.available_rect_before_wrap();
        let row_height = 22.0;

        egui::ScrollArea::vertical()
            .max_height(room.height())
            .show_rows(ui, row_height, rows.len(), |ui, range| {
                for (number, row) in &rows[range] {
                    let is_picked = *number == selected;
                    let colour = status_colour(&palette, row.status);

                    if is_picked {
                        ui.painter().rect_filled(
                            ui.max_rect(),
                            CornerRadius::same(4),
                            palette.raised,
                        );
                    }

                    table_line(
                        ui,
                        [
                            Cell::new(row.name.clone(), palette.text, 13.0, columns.game),
                            Cell::new(row.launcher.clone(), palette.muted, 12.0, columns.launcher),
                            Cell::new(row.saves.to_string(), palette.text, 12.0, columns.saves),
                            Cell::new(human_size(row.size), palette.text, 12.0, columns.size),
                            Cell::new(
                                row.last_backup.clone().unwrap_or_else(|| "never".into()),
                                palette.muted,
                                12.0,
                                columns.backup,
                            ),
                            Cell::new(row.status.label(), colour, 12.0, columns.status),
                        ],
                        row_height,
                    );
                }
            });
    }
}
