//! Drawing the interface.

use super::{App, Instant, PendingAction, RichText, Status, Stroke, Visuals};
use crate::design;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();

        // The window only asks for another frame while something is actually
        // moving: a background job, the breathing glow, or an easing animation.
        // Once everything settles it goes back to sleep, so an idle Pandora
        // costs nothing.
        let busy = self.is_busy();
        let mut animating = self.animations.step(now);

        let backed = self
            .rows
            .iter()
            .filter(|row| row.status != Status::Missing)
            .count();
        #[allow(clippy::cast_precision_loss)]
        let target = if self.rows.is_empty() {
            0.0
        } else {
            backed as f32 / self.rows.len() as f32
        };
        self.coverage.set_target(target, now);
        animating |= self.coverage.step(now);

        // The pulse only breathes while there is work going on. An animation
        // that never ends would keep the window awake for nothing.
        if busy {
            if !self.pulse.is_moving() {
                let next = if self.pulse.value() >= 1.0 { 0.0 } else { 1.0 };
                self.pulse.set_target(next, now);
            }
        } else if self.pulse.value() > 0.0 && !self.pulse.is_moving() {
            self.pulse.set_target(0.0, now);
        }
        animating |= self.pulse.step(now);

        if busy || animating {
            ui.ctx().request_repaint();
        }

        self.check_job();

        if self.applied_palette != Some(self.palette) {
            ui.ctx().set_visuals(self.visuals());
            self.applied_palette = Some(self.palette);
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(self.palette.background)
                    .inner_margin(design::SPACE_MD + 2.0),
            )
            .show(ui, |ui| {
                let pulse = self.pulse.value();
                self.draw_box(ui, pulse);
            });

        self.draw_settings(ui);
        self.draw_action_window(ui);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let color = self.palette.background;
        [
            f32::from(color.r()) / 255.0,
            f32::from(color.g()) / 255.0,
            f32::from(color.b()) / 255.0,
            1.0,
        ]
    }
}

impl App {
    /// Ask for the password needed by an encrypted backup or restore.
    fn draw_action_window(&mut self, ui: &egui::Ui) {
        let Some(action) = self.action else {
            return;
        };

        let title = match action {
            PendingAction::Backup => "Unlock backup",
            PendingAction::BackupAll => "Unlock backups",
            PendingAction::Restore => "Unlock backup to restore",
        };

        let mut submit = false;
        let mut cancel = false;

        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ui.ctx(), |ui| {
                ui.set_width(320.0);
                let response = ui.add(
                    egui::TextEdit::singleline(&mut *self.password)
                        .password(true)
                        .hint_text("Password"),
                );
                if std::mem::take(&mut self.focus_password) {
                    response.request_focus();
                }
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit = true;
                }

                ui.add_space(design::SPACE_SM);
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                    if ui.button("Continue").clicked() {
                        submit = true;
                    }
                });
            });

        if cancel {
            self.cancel_action();
        } else if submit {
            self.confirm_action();
        }
    }

    /// The colors egui should use.
    fn visuals(&self) -> egui::Visuals {
        let palette = self.palette;
        let mut visuals = Visuals::dark();

        visuals.panel_fill = palette.background;
        visuals.window_fill = palette.surface;
        visuals.extreme_bg_color = palette.background;
        visuals.faint_bg_color = palette.surface;
        visuals.override_text_color = Some(palette.text);
        visuals.hyperlink_color = palette.glow;
        visuals.selection.bg_fill = palette.selected;
        visuals.selection.stroke = Stroke::new(1.0, palette.glow);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.glow.gamma_multiply(0.7));
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, palette.glow);
        visuals.widgets.inactive.weak_bg_fill = palette.surface;
        visuals.widgets.hovered.weak_bg_fill = palette.raised;
        visuals.widgets.active.weak_bg_fill = palette.raised;
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(design::RADIUS_SM);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(design::RADIUS_SM);
        visuals.widgets.active.corner_radius = egui::CornerRadius::same(design::RADIUS_SM);

        visuals
    }

    /// Open the settings window, with the folder the backups go in filled in.
    ///
    /// The folder is only filled in the first time. Opening the window again
    /// keeps what was typed, so closing it by accident does not throw away a
    /// half-typed path.
    pub fn open_settings(&mut self) {
        if self.settings.backup_dir.is_empty()
            && let Some(dir) = self.backup_dir()
        {
            self.settings.backup_dir = dir.to_string_lossy().to_string();
        }

        self.settings.open = true;
    }

    /// Open the settings window, or close it when it is already open.
    ///
    /// The button is a switch, so the same button that opened the window puts
    /// it away again.
    pub fn toggle_settings(&mut self) {
        if self.settings.open {
            self.settings.open = false;
        } else {
            self.open_settings();
        }
    }

    /// Draw the box, and everything in it.
    pub fn draw_box(&mut self, ui: &mut egui::Ui, pulse: f32) {
        let palette = self.palette;

        let area = ui.available_rect_before_wrap().shrink(design::UNIT);

        ui.painter().rect_filled(
            area,
            egui::CornerRadius::same(design::RADIUS_LG),
            palette.surface,
        );

        ui.painter().rect_stroke(
            area,
            egui::CornerRadius::same(design::RADIUS_LG),
            palette.box_stroke(),
            egui::StrokeKind::Inside,
        );

        let inner = area.shrink(design::SPACE_XL);

        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Pandora")
                        .size(design::TYPE_DISPLAY)
                        .color(palette.highlight.lerp_to_gamma(palette.glow, pulse))
                        .strong(),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(message) = &self.message {
                        ui.label(
                            RichText::new(message.clone())
                                .color(palette.accent_alt)
                                .size(design::TYPE_BODY),
                        );
                        ui.add_space(design::SPACE_MD);
                    }
                    let colour = if self.settings.open {
                        palette.text
                    } else {
                        palette.muted
                    };

                    let response = ui.button(
                        RichText::new("Settings")
                            .color(colour)
                            .size(design::TYPE_BODY),
                    );

                    if response.clicked() {
                        self.toggle_settings();
                    }
                });
            });

            ui.add_space(design::SPACE_MD);

            self.draw_bar(ui);
            self.draw_shapes(ui);
            ui.add_space(design::SPACE_SM + 2.0);

            let rest = ui.available_rect_before_wrap();
            self.draw_shape(ui, rest);
        });
    }
}
