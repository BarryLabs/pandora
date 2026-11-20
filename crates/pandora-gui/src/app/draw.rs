//! Drawing the interface.

use super::{App, Duration, Instant, PendingAction, RichText, Stroke, Visuals};

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();

        // Move the animations along, and see if any of them are still going.
        self.animations.step(now);
        let pulse = self.pulse.value();

        // The pulse only breathes while there is work going on. An animation
        // that never ends would keep the window awake for nothing.
        if self.is_busy() {
            if !self.pulse.is_moving() {
                let target = if self.pulse.value() >= 1.0 { 0.0 } else { 1.0 };
                self.pulse.set_target(target, now);
            }
            self.pulse.step(now);
            // Something is happening, so another frame is needed.
            ui.ctx().request_repaint();
        } else {
            // Nothing is happening. The window can sleep until the user does
            // something.
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }

        self.check_job();

        ui.ctx().set_visuals(self.visuals());

        // The box: everything lives inside it.
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(self.palette.background)
                    .inner_margin(14.0),
            )
            .show(ui, |ui| {
                self.draw_box(ui, pulse);
            });

        // The settings and password prompt float over the window.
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
                // Enter submits, the way a form does.
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit = true;
                }

                ui.add_space(8.0);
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

        visuals
    }

    /// Open the settings window, with the folder the backups go in filled in.
    pub fn open_settings(&mut self) {
        if let Some(dir) = self.backup_dir() {
            self.settings.backup_dir = dir.to_string_lossy().to_string();
        }

        self.settings.open = true;
    }

    /// Draw the box, and everything in it.
    pub fn draw_box(&mut self, ui: &mut egui::Ui, pulse: f32) {
        let palette = self.palette;

        // The box is the whole window, with a hair of room around it.
        let area = ui.available_rect_before_wrap().shrink(2.0);

        // The inside of the box.
        ui.painter()
            .rect_filled(area, egui::CornerRadius::same(14), palette.surface);

        // The light on its edge.
        ui.painter().rect_stroke(
            area,
            egui::CornerRadius::same(14),
            palette.box_stroke(),
            egui::StrokeKind::Inside,
        );

        // The contents, inside the box.
        let inner = area.shrink(18.0);

        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            // The heading, with the light on it.
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Pandora")
                        .size(26.0)
                        .color(palette.highlight.lerp_to_gamma(palette.glow, pulse))
                        .strong(),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(message) = &self.message {
                        ui.label(
                            RichText::new(message.clone())
                                .color(palette.accent_alt)
                                .size(12.0),
                        );
                        ui.add_space(12.0);
                    }
                    if ui
                        .button(RichText::new("Settings").color(palette.muted).size(12.0))
                        .clicked()
                    {
                        self.open_settings();
                    }
                });
            });

            ui.add_space(12.0);

            // The search bar and the shape buttons.
            self.draw_bar(ui);
            self.draw_shapes(ui);
            ui.add_space(10.0);

            // The shape of the interface, in the room that is left.
            let rest = ui.available_rect_before_wrap();
            self.draw_shape(ui, rest);
        });
    }
}
