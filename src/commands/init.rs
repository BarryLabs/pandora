use anyhow::{Context, Result};
use pandora::config::Config;

/// Write an example config file to the default location, unless one exists.
pub fn run() -> Result<()> {
    let config_dir = dirs::config_dir()
        .context("Could not determine config directory...")?
        .join("pandora");
    let config_path = config_dir.join("config.toml");

    if config_path.exists() {
        println!("Config already exists at: {}", config_path.display());
        println!("Delete it first to regenerate.");
        return Ok(());
    }

    std::fs::create_dir_all(&config_dir)?;
    Config::save_example(&config_path)?;
    println!("Created example config at: {}", config_path.display());

    Ok(())
}
