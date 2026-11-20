use anyhow::Result;
use pandora_core::config::Config;

/// Write a starter config file, unless there is one already.
pub fn run() -> Result<()> {
    // The same place every other command looks, so the environment variable
    // for a different file is honoured.
    let config_path = Config::path()?;
    let config_dir = config_path.parent().map_or_else(
        || std::path::PathBuf::from("."),
        std::path::Path::to_path_buf,
    );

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
