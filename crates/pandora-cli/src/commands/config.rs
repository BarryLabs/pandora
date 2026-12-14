use anyhow::Result;
use pandora_core::config::Config;
use std::path::Path;

/// Print where the config file is, and optionally what is in it.
pub fn run(path: &Path, show: bool) -> Result<()> {
    println!("Config path: {}", path.display());
    println!("Status: {}", status(path));
    println!("GameTDB: {}", gametdb_status());

    if show {
        if path.exists() {
            println!();
            println!("{}", std::fs::read_to_string(path)?);
        } else {
            println!("No config file to display.");
        }
    }

    Ok(())
}

/// Change a setting in the config file.
pub fn set(path: &Path, key: &str, value: &str) -> Result<()> {
    Config::set_value_at(path, key, value)?;
    println!("Set {key} to {value} in {}", path.display());
    Ok(())
}

/// Show one setting from the config file.
pub fn get(path: &Path, key: &str) -> Result<()> {
    match Config::get_value_at(path, key)? {
        Some(value) => println!("{key} = {}", toml_to_string(&value)),
        None => println!("{key} is not set."),
    }

    Ok(())
}

/// Remove a setting from the config file.
pub fn unset(path: &Path, key: &str) -> Result<()> {
    if Config::unset_value_at(path, key)? {
        println!("Removed {key} from {}", path.display());
    } else {
        println!("{key} was not set.");
    }
    Ok(())
}

/// A setting, as it would be written in the config file.
fn toml_to_string(value: &toml::Value) -> String {
    match value {
        toml::Value::String(text) => format!("\"{text}\""),
        other => other.to_string(),
    }
}

/// Describe the state of the config file.
fn status(path: &std::path::Path) -> String {
    if !path.exists() {
        return "not found (defaults in use)".to_string();
    }
    match Config::from_file(path) {
        Ok(_) => "valid".to_string(),
        Err(e) => format!("INVALID: {e:#}"),
    }
}

/// Describe whether `GameTDB`'s `wiitdb.xml` is in place.
fn gametdb_status() -> String {
    match pandora_core::gametdb::default_path() {
        Some(path) if path.is_file() => format!("found at {}", path.display()),
        Some(path) => format!("not found (place `wiitdb.xml` at {})", path.display()),
        None => "not found (no config directory)".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::status;

    #[test]
    fn status_checks_the_given_file_not_the_default() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "ui.no_color = true\n")?;
        assert_eq!(status(&path), "valid");

        std::fs::write(&path, "ui = [not valid toml\n")?;
        assert!(status(&path).starts_with("INVALID:"));
        Ok(())
    }
}
