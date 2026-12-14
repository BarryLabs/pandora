//! The settings window.
//!
//! Everything in here is written to the config file, so the changes are there
//! for the command line and the terminal interface as well.

use crate::app::{App, validate_backup_dir};
use crate::design;
use crate::theme::Palette;
use egui::{Align2, RichText, Ui};
use pandora_core::config::Config;
use pandora_core::theme::ThemeName;

/// What the settings window holds.
#[derive(Default)]
pub struct Settings {
    /// Whether the window is open.
    pub open: bool,
    /// The folder the backups go in, as it is typed.
    pub backup_dir: String,
}

impl App {
    /// Draw the settings window.
    ///
    /// It floats over the window, so it can be opened and closed without
    /// moving anything else. Escape closes it, and the button that opened it
    /// closes it again.
    pub fn draw_settings(&mut self, ui: &mut Ui) {
        if !self.settings.open {
            return;
        }

        // Leave Escape to the password prompt if one is open at the same time.
        if self.action.is_none()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.settings.open = false;
            return;
        }

        let palette = self.palette;

        let mut open = self.settings.open;

        egui::Window::new("Settings")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::RIGHT_TOP, egui::vec2(-design::SPACE_XL, 56.0))
            .frame(
                egui::Frame::new()
                    .fill(palette.raised)
                    .stroke(egui::Stroke::new(1.0, palette.border))
                    .corner_radius(egui::CornerRadius::same(design::RADIUS_MD))
                    .inner_margin(design::SPACE_MD),
            )
            .show(ui.ctx(), |ui| {
                ui.set_width(360.0);

                self.draw_look(ui, palette);
                ui.add_space(design::SPACE_SM);
                self.draw_backups(ui, palette);
                ui.add_space(design::SPACE_SM);
                self.draw_file(ui, palette);
                ui.add_space(design::SPACE_SM);

                ui.horizontal(|ui| {
                    if ui
                        .add(design::secondary_button(&palette, "Close"))
                        .clicked()
                    {
                        self.settings.open = false;
                    }
                });
            });

        self.settings.open = open;
    }

    /// How it looks.
    fn draw_look(&mut self, ui: &mut Ui, palette: Palette) {
        heading(ui, palette, "Look");

        ui.horizontal_wrapped(|ui| {
            for theme in ThemeName::ALL {
                let picked = self.config.ui.theme == theme;

                if ui.selectable_label(picked, theme.label()).clicked() {
                    self.set_theme(theme);
                }
            }
        });
    }

    /// How the backups are made.
    fn draw_backups(&mut self, ui: &mut Ui, palette: Palette) {
        heading(ui, palette, "Backups");

        ui.horizontal(|ui| {
            ui.label(RichText::new("Folder").color(palette.muted));

            let response = ui
                .add_sized(
                    [210.0, 20.0],
                    egui::TextEdit::singleline(&mut self.settings.backup_dir),
                )
                .accessible_name("The folder the backups go in");

            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.use_backup_dir();
            }

            if ui.button("Use").clicked() {
                self.use_backup_dir();
            }
        });

        let mut encrypt = self.config.backup.default_encrypt;
        if ui.checkbox(&mut encrypt, "Encrypt new backups").changed() {
            self.config.backup.default_encrypt = encrypt;
            self.save_setting(
                "backup.default_encrypt",
                if encrypt { "true" } else { "false" },
            );
        }

        let mut plaintext = self.config.backup.keep_plaintext;
        if ui
            .checkbox(&mut plaintext, "Keep a plaintext copy")
            .changed()
        {
            self.config.backup.keep_plaintext = plaintext;
            self.save_setting(
                "backup.keep_plaintext",
                if plaintext { "true" } else { "false" },
            );
        }

        let mut safety = self.config.backup.pre_restore_backup;
        if ui
            .checkbox(&mut safety, "Back up before restoring")
            .changed()
        {
            self.config.backup.pre_restore_backup = safety;
            self.save_setting(
                "backup.pre_restore_backup",
                if safety { "true" } else { "false" },
            );
        }

        ui.horizontal(|ui| {
            ui.label(RichText::new("Keep").color(palette.muted));

            let mut keep =
                u32::try_from(self.config.backup.retention_count.unwrap_or(0)).unwrap_or_default();
            let slider = ui
                .add(egui::Slider::new(&mut keep, 0..=50).suffix(" backups"))
                .accessible_name("How many backups to keep");

            if slider.changed() {
                self.config.backup.retention_count = (keep > 0).then_some(keep as usize);
                if keep == 0 {
                    self.unset_setting("backup.retention_count");
                } else {
                    self.save_setting("backup.retention_count", &keep.to_string());
                }
            }

            if keep == 0 {
                ui.label(RichText::new("all of them").color(palette.muted).size(11.0));
            }
        });

        ui.horizontal(|ui| {
            ui.label(RichText::new("Steam").color(palette.muted));

            let mut mode = self.config.backup.steam_mode;
            let changed = ui
                .selectable_value(&mut mode, pandora_core::config::SteamMode::Saves, "Saves")
                .changed()
                | ui.selectable_value(
                    &mut mode,
                    pandora_core::config::SteamMode::Installs,
                    "Installs",
                )
                .changed();

            if changed {
                self.config.backup.steam_mode = mode;
                self.save_setting("backup.steam_mode", mode.as_str());
            }
        });
    }

    /// Where the settings are kept.
    fn draw_file(&mut self, ui: &mut Ui, palette: Palette) {
        heading(ui, palette, "The settings file");

        let path = self.config.source_path().ok();

        match &path {
            Some(path) => {
                ui.label(
                    RichText::new(path.to_string_lossy().to_string())
                        .color(palette.muted)
                        .size(11.0),
                );

                if let Some(parent) = path.parent()
                    && can_open_folders()
                    && ui.button("Open the folder").clicked()
                    && let Err(error) = open_folder(parent)
                {
                    self.message = Some(format!("Could not open the folder: {error}"));
                }
            }
            None => {
                ui.label(
                    RichText::new("The settings file could not be found.")
                        .color(palette.warning)
                        .size(11.0),
                );
            }
        }
    }

    /// Change the theme, and remember it.
    pub fn set_theme(&mut self, theme: ThemeName) {
        self.config.ui.theme = theme;
        self.palette = Palette::of(theme);
        self.save_setting("ui.theme", theme.as_str());
    }

    /// Use the folder that was typed in, once it has been checked.
    ///
    /// Nothing is saved when the folder is refused, and the reason is shown.
    pub fn use_backup_dir(&mut self) {
        let dir = match validate_backup_dir(&self.settings.backup_dir) {
            Ok(dir) => dir,
            Err(reason) => {
                self.message = Some(reason.to_string());
                return;
            }
        };

        self.config.paths.backup_dir = Some(dir.clone());
        self.save_setting("paths.backup_dir", &dir.to_string_lossy());
        self.settings.backup_dir = dir.to_string_lossy().to_string();
    }

    /// Remove a setting from the config file.
    pub fn unset_setting(&mut self, key: &str) {
        let path = match self.config.source_path() {
            Ok(path) => path,
            Err(e) => {
                self.message = Some(format!("Could not find the settings file: {e}"));
                return;
            }
        };

        match Config::unset_value_at(&path, key) {
            Ok(_) => self.message = Some(format!("{key} removed")),
            Err(e) => self.message = Some(format!("Could not remove {key}: {e}")),
        }
    }

    /// Write a setting to the config file, and say how it went.
    pub fn save_setting(&mut self, key: &str, value: &str) {
        let path = match self.config.source_path() {
            Ok(path) => path,
            Err(e) => {
                self.message = Some(format!("Could not find the settings file: {e}"));
                return;
            }
        };

        match Config::set_value_at(&path, key, value) {
            Ok(()) => {
                self.message = Some(format!("{key} saved"));
                // Discovery settings change what the window should show, so
                // look for saves again rather than leaving stale rows on screen.
                if key.starts_with("paths.") || key.starts_with("backup.") {
                    self.start_scan();
                }
            }
            Err(e) => self.message = Some(format!("Could not save {key}: {e}")),
        }
    }
}

/// The heading of a part of the window.
fn heading(ui: &mut Ui, palette: Palette, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .color(palette.highlight)
            .size(11.0)
            .strong(),
    );
    ui.add_space(4.0);
}

/// Whether this system has a way to open a folder in a file manager.
///
/// The button is only offered where the program that opens folders is one the
/// user already has: Explorer on Windows, Finder on macOS, and `xdg-open` on a
/// desktop Linux or BSD system. A server, a container or a remote session has
/// no desktop session, and starting a program there is not wanted.
#[must_use]
pub fn can_open_folders() -> bool {
    #[cfg(target_os = "windows")]
    {
        true
    }
    #[cfg(target_os = "macos")]
    {
        true
    }
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        has_desktop_session()
    }
    #[cfg(not(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "linux",
        target_os = "freebsd"
    )))]
    {
        false
    }
}

/// Whether a desktop session is running, which is what `xdg-open` needs.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn has_desktop_session() -> bool {
    let has_display = std::env::var_os("DISPLAY").is_some_and(|d| !d.is_empty())
        || std::env::var_os("WAYLAND_DISPLAY").is_some_and(|d| !d.is_empty());
    let remote = std::env::var_os("SSH_CONNECTION").is_some();
    has_display && !remote
}

/// Open a folder in the file manager.
///
/// Every system has its own way of asking for this. The program is started
/// directly with the path as one argument, never through a shell, so a path
/// cannot be used to run anything else.
fn open_folder(path: &std::path::Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    let (program, separate_options) = ("explorer", false);
    #[cfg(target_os = "macos")]
    let (program, separate_options) = ("open", false);
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    let (program, separate_options) = ("xdg-open", true);
    #[cfg(not(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "linux",
        target_os = "freebsd"
    )))]
    {
        let _ = path;
        return Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "this system has no way to open a folder",
        ));
    }

    #[cfg(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "linux",
        target_os = "freebsd"
    ))]
    {
        // The path is one argument and never goes through a shell, and the
        // program is the one this build chose, so nothing else can be run.
        let mut command = std::process::Command::new(program);
        if separate_options {
            command.arg("--");
        }
        command.arg(path).spawn().map(|_| ())
    }
}
