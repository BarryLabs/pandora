use anyhow::Result;
use pandora::config::Config;

/// Print the config file location, and optionally its contents.
pub fn run(show: bool) -> Result<()> {
    let path = Config::path()?;
    println!("Config path: {}", path.display());
    println!("Status: {}", status(&path));
    println!("GameTDB: {}", gametdb_status());

    if show {
        if path.exists() {
            println!();
            println!("{}", std::fs::read_to_string(&path)?);
        } else {
            println!("No config file to display.");
        }
    }

    Ok(())
}

/// Describe whether the config file is absent, valid, or present but unusable.
fn status(path: &std::path::Path) -> String {
    if !path.exists() {
        return "not found (defaults in use)".to_string();
    }
    match Config::load() {
        Ok(_) => "valid".to_string(),
        Err(e) => format!("INVALID: {:#}", e),
    }
}

/// Describe whether GameTDB's `wiitdb.xml` is in place, where Pandora looks for it.
fn gametdb_status() -> String {
    match pandora::gametdb::default_path() {
        Some(path) if path.is_file() => format!("found at {}", path.display()),
        Some(path) => format!("not found (place wiitdb.xml at {})", path.display()),
        None => "not found (no config directory)".to_string(),
    }
}
