//! Optional title database that maps technical IDs to readable names.
//!
//! Switch title IDs, Steam app IDs, and Dolphin game codes all need one. Entries
//! live in `titles.toml` or `titles.json` next to `config.toml`, keyed by
//! `<launcher>:<id>`, for example `"steam:1234560" = "Hades"`.

use crate::cli::Launcher;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TitleDb {
    /// Display names keyed by `<launcher>:<id>` (lowercase), for example
    /// `"yuzu:0100000000010000"`.
    pub titles: HashMap<String, String>,
}

impl TitleDb {
    /// The name listed for a launcher's ID, if there is one.
    pub fn name(&self, launcher: Launcher, id: &str) -> Option<&str> {
        self.titles.get(&key(launcher, id)).map(String::as_str)
    }

    /// Load a database from a `.json` or `.toml` file. A missing file gives an empty
    /// database. An unreadable or malformed file is an error.
    pub fn load(path: &Path) -> Result<Self> {
        if !path.is_file() {
            return Ok(Self::default());
        }

        let text = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read title database: {}...", path.display()))?;
        let context = || format!("Failed to parse title database: {}...", path.display());

        let is_json = path.extension().and_then(|e| e.to_str()) == Some("json");
        let db = if is_json {
            serde_json::from_str(&text).with_context(context)?
        } else {
            toml::from_str(&text).with_context(context)?
        };
        Ok(db)
    }
}

/// The key a launcher's ID is stored under.
pub fn key(launcher: Launcher, id: &str) -> String {
    format!("{}:{}", launcher, id.to_lowercase())
}

/// The name for a launcher's ID, or the ID itself when there is no name.
pub fn resolve_name(db: Option<&TitleDb>, launcher: Launcher, raw: &str) -> String {
    db.and_then(|db| db.name(launcher, raw))
        .unwrap_or(raw)
        .to_string()
}

/// Load a title database. See [`TitleDb::load`].
pub fn load(path: &Path) -> Result<TitleDb> {
    TitleDb::load(path)
}
