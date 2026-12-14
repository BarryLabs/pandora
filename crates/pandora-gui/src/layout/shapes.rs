//! Choosing the shape to draw, and the bar along the top.

use super::{Align, App, CornerRadius, Layout, RichText, Shape, Stroke};
use crate::design;

impl App {
    /// Draw the interface in the shape it is in.
    ///
    /// The area is the room the shape has to sit in.
    pub fn draw_shape(&mut self, ui: &mut egui::Ui, area: egui::Rect) {
        match self.shape {
            Shape::Dashboard => self.draw_dashboard_shape(ui, area),
            Shape::Library => self.draw_library_shape(ui, area),
            Shape::Table => self.draw_table_shape(ui, area),
        }
    }

    /// The bar along the top, in every shape.
    pub fn draw_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Search your games")
                    .desired_width(240.0),
            );
            if response.changed() {
                self.filtered = self.filter();
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .button(RichText::new("↻").size(design::TYPE_BODY))
                    .on_hover_text("Look for saves again")
                    .clicked()
                {
                    self.refresh();
                }

                ui.add_space(design::SPACE_SM);
                if ui
                    .add(design::primary_button(&self.palette, "Back up selected"))
                    .clicked()
                {
                    self.backup_selected();
                }
                ui.add_space(design::SPACE_SM);
                if ui
                    .add(design::secondary_button(&self.palette, "Restore latest"))
                    .clicked()
                {
                    self.restore_selected();
                }
            });
        });

        ui.add_space(design::SPACE_MD);
    }

    /// The shape buttons, so the shapes can be looked at.
    pub fn draw_shapes(&mut self, ui: &mut egui::Ui) {
        let palette = self.palette;

        ui.horizontal(|ui| {
            for shape in Shape::ALL {
                let picked = shape == self.shape;
                let button = egui::Button::new(
                    RichText::new(shape.label())
                        .size(design::TYPE_CAPTION)
                        .color(if picked {
                            palette.background
                        } else {
                            palette.muted
                        })
                        .strong(),
                )
                .fill(if picked { palette.glow } else { palette.raised })
                .stroke(Stroke::new(
                    1.0,
                    if picked { palette.glow } else { palette.border },
                ))
                .corner_radius(CornerRadius::same(design::RADIUS_SM));

                if ui.add(button).clicked() {
                    self.shape = shape;
                }
                ui.add_space(design::SPACE_SM);
            }
        });
    }
}
