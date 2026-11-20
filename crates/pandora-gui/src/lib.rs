//! The graphical interface to Pandora.
//!
//! The window is put to sleep when nothing is happening, so the app costs
//! nothing while it waits. See [`app`] for how that is arranged.

pub mod anim;
pub mod app;
pub mod layout;
pub mod row;
pub mod settings;
pub mod theme;

use anyhow::Result;
use app::App;

/// Start the window.
///
/// The settings are passed in, so the command line tool can hand over the
/// settings it has already read.
pub fn run(config: pandora_core::config::Config) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Pandora")
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([640.0, 480.0]),
        // The window sleeps when nothing is happening, so the app costs
        // nothing while it is waiting.
        run_and_return: true,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Pandora",
        options,
        Box::new(|_cc| Ok(Box::new(App::new(config)))),
    )?;

    Ok(())
}
