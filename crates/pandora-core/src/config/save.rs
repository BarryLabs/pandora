//! Writing the config back to disk, for the theme, the window position and the settings.

use super::{Config, Context, EmulatorPaths, Result, ThemeName, default_steam_path};

impl Config {
    /// Save the theme to the config file.
    ///
    /// Only `ui.theme` changes. Comments in the file are lost, because the
    /// file is written back out from what was read.
    pub fn save_theme(theme: ThemeName) -> Result<()> {
        Self::save_theme_at(&Self::path()?, theme)
    }

    /// Save the theme to a config file.
    pub fn save_theme_at(path: &std::path::Path, theme: ThemeName) -> Result<()> {
        let mut table: toml::Table = match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text)
                .with_context(|| format!("Failed to parse config file: {}...", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => toml::Table::new(),
            Err(e) => {
                return Err(e).with_context(|| format!("Failed to read {}...", path.display()));
            }
        };

        let ui = table
            .entry("ui")
            .or_insert_with(|| toml::Value::Table(toml::Table::new()))
            .as_table_mut()
            .context("The [ui] setting in the config file is not a table...")?;
        ui.insert(
            "theme".to_string(),
            toml::Value::try_from(theme).context("Failed to serialize theme...")?,
        );

        let text = toml::to_string_pretty(&table).context("Failed to serialize config...")?;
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

    /// Remember where the user was, so it is there next time.
    pub fn save_position(launcher: Option<String>, game: Option<String>) -> Result<()> {
        Self::save_position_at(&Self::path()?, launcher, game)
    }

    /// Remember where the user was, in a config file.
    pub fn save_position_at(
        path: &std::path::Path,
        launcher: Option<String>,
        game: Option<String>,
    ) -> Result<()> {
        let mut table = Self::read_table(path)?;

        let ui = table
            .entry("ui")
            .or_insert_with(|| toml::Value::Table(toml::Table::new()))
            .as_table_mut()
            .context("The [ui] setting in the config file is not a table...")?;

        match launcher {
            Some(launcher) => {
                ui.insert("last_launcher".to_string(), toml::Value::String(launcher));
            }
            None => {
                ui.remove("last_launcher");
            }
        }

        match game {
            Some(game) => {
                ui.insert("last_game".to_string(), toml::Value::String(game));
            }
            None => {
                ui.remove("last_game");
            }
        }

        Self::write_table(path, &table)
    }

    /// Write a starter config file.
    pub fn save_example(path: impl AsRef<std::path::Path>) -> Result<()> {
        let path = path.as_ref();

        let example = Self {
            paths: EmulatorPaths {
                steam: default_steam_path(),
                ..Default::default()
            },
            ..Default::default()
        };

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, toml::to_string_pretty(&example)?)?;
        Ok(())
    }

    /// Save the theme back to the file these settings came from.
    pub fn save_theme_to_source(&self, theme: ThemeName) -> Result<()> {
        Self::save_theme_at(&self.source_path()?, theme)
    }

    /// Remember where the user was, in the file these settings came from.
    pub fn save_position_to_source(
        &self,
        launcher: Option<String>,
        game: Option<String>,
    ) -> Result<()> {
        Self::save_position_at(&self.source_path()?, launcher, game)
    }
}
