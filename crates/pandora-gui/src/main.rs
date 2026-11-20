//! The graphical interface to Pandora.

use anyhow::Result;

fn main() -> Result<()> {
    let config = pandora_core::config::Config::load()?;
    pandora_gui::run(config)
}
