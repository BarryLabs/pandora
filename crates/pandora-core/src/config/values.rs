//! Reading and changing single settings by their dotted name, such as `ui.theme`.

use super::{Config, Context, Result, set_at, unset_at, value_at};

impl Config {
    /// Read a setting from the config file.
    ///
    /// The key is the path to the setting, such as `backup.retention_count`.
    /// `None` means the setting is not in the file.
    pub fn get_value(key: &str) -> Result<Option<toml::Value>> {
        Self::get_value_at(&Self::path()?, key)
    }

    /// Read a setting from a config file.
    pub fn get_value_at(path: &std::path::Path, key: &str) -> Result<Option<toml::Value>> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                return Err(e).with_context(|| format!("Failed to read {}...", path.display()));
            }
        };

        let table: toml::Table = toml::from_str(&text)
            .with_context(|| format!("Failed to parse config file: {}...", path.display()))?;

        Ok(value_at(&table, key).cloned())
    }

    /// Change a setting in the config file.
    ///
    /// The key is the path to the setting, such as `backup.retention_count`.
    /// The value is read as a TOML value, so `5`, `true` and `"text"` all
    /// work.
    pub fn set_value(key: &str, value: &str) -> Result<()> {
        Self::set_value_at(&Self::path()?, key, value)
    }

    /// Change a setting in a config file.
    pub fn set_value_at(path: &std::path::Path, key: &str, value: &str) -> Result<()> {
        let mut table = Self::read_table(path)?;

        // A number or a word is read as itself. Anything else has to be a
        // quoted string, the way TOML writes it.
        let parsed: toml::Value = value
            .parse()
            .unwrap_or_else(|_| toml::Value::String(value.to_string()));

        set_at(&mut table, key, parsed)
            .with_context(|| format!("Could not set '{key}' in {}...", path.display()))?;

        Self::write_table(path, &table)
    }

    /// Remove a setting from the config file.
    ///
    /// Returns whether the setting was there to begin with.
    pub fn unset_value(key: &str) -> Result<bool> {
        Self::unset_value_at(&Self::path()?, key)
    }

    /// Remove a setting from a config file.
    pub fn unset_value_at(path: &std::path::Path, key: &str) -> Result<bool> {
        let mut table = Self::read_table(path)?;

        if !unset_at(&mut table, key) {
            return Ok(false);
        }

        Self::write_table(path, &table)?;
        Ok(true)
    }

    /// Read the config file into a table.
    pub(super) fn read_table(path: &std::path::Path) -> Result<toml::Table> {
        match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text)
                .with_context(|| format!("Failed to parse config file: {}...", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(toml::Table::new()),
            Err(e) => Err(e).with_context(|| format!("Failed to read {}...", path.display())),
        }
    }

    /// Write a table back to the config file.
    pub(super) fn write_table(path: &std::path::Path, table: &toml::Table) -> Result<()> {
        let text = toml::to_string_pretty(table).context("Failed to serialize config...")?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create {}...", parent.display()))?;
        }
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, text)
            .with_context(|| format!("Failed to write {}...", tmp.display()))?;
        crate::file::replace_file(&tmp, path)
            .with_context(|| format!("Failed to replace {}...", path.display()))?;
        crate::file::restrict(path)
            .with_context(|| format!("Failed to protect {}...", path.display()))?;
        Ok(())
    }
}
