//! Optional title database for mapping technical game IDs to human-readable names.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Optional game title database that maps technical IDs (e.g. Switch title IDs
/// or Steam app IDs) to human-readable names.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TitleDb {
    /// Maps launcher-specific keys to display names.
    /// Keys are typically formed as "<launcher>:<id>", for example
    /// "yuzu:0100000000010000" or "steam:1234560".
    pub titles: HashMap<String, String>,
}

/// Format a key understood by the title database.
pub fn key(launcher: crate::cli::Launcher, id: &str) -> String {
    format!("{}:{}", launcher, id.to_lowercase())
}

/// Attempt to derive a human-readable name from a raw game ID and launcher.
/// Falls back to the raw ID when no mapping exists.
pub fn resolve_name(db: Option<&TitleDb>, launcher: crate::cli::Launcher, raw: &str) -> String {
    if let Some(db) = db
        && let Some(name) = db.titles.get(&key(launcher, raw))
    {
        return name.clone();
    }

    raw.to_string()
}

/// Load a title database from a JSON or TOML file.
/// Returns an empty database if the file does not exist.
pub fn load(path: &Path) -> Result<TitleDb> {
    if !path.exists() {
        return Ok(TitleDb::default());
    }

    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read title database: {}...", path.display()))?;

    if path.extension().and_then(|e| e.to_str()) == Some("json") {
        serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse title database: {}...", path.display()))
    } else {
        toml::from_str(&content)
            .with_context(|| format!("Failed to parse title database: {}...", path.display()))
    }
}
