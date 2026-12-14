//! Configuration loading and emulator path resolution.
//!
//! The types are here. Loading is in `load`, writing it back is in `save`, and
//! reading or changing one setting by name is in `values`.

mod load;
mod save;
mod values;

use crate::theme::ThemeName;
use crate::titledb::TitleDb;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Everything Pandora can be told to do.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub paths: EmulatorPaths,
    /// Where the saves of a game are, when Pandora cannot work it out.
    ///
    /// The key is the launcher and the name of the game, such as
    /// `lutris:Escape from Tarkov`.
    #[serde(default)]
    pub saves: std::collections::HashMap<String, PathBuf>,
    #[serde(default)]
    pub backup: BackupSettings,
    #[serde(default)]
    pub encryption: EncryptionSettings,
    #[serde(default)]
    pub ui: UiSettings,
    #[serde(skip)]
    pub title_db: Option<TitleDb>,
    /// Where the settings were read from, so changes go back to the same file.
    #[serde(skip)]
    pub source: Option<PathBuf>,
}

/// Where the saves and backups live.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EmulatorPaths {
    pub ares: Option<PathBuf>,
    pub azahar: Option<PathBuf>,
    pub cemu: Option<PathBuf>,
    pub citra: Option<PathBuf>,
    pub citron: Option<PathBuf>,
    pub dolphin: Option<PathBuf>,
    pub duckstation: Option<PathBuf>,
    pub eden: Option<PathBuf>,
    pub flycast: Option<PathBuf>,
    pub lutris: Option<PathBuf>,
    pub bottles: Option<PathBuf>,
    pub mame: Option<PathBuf>,
    pub mednafen: Option<PathBuf>,
    pub melonds: Option<PathBuf>,
    pub mesen: Option<PathBuf>,
    pub mgba: Option<PathBuf>,
    pub mupen64plus: Option<PathBuf>,
    pub nestopia: Option<PathBuf>,
    pub pcsx2: Option<PathBuf>,
    pub ppsspp: Option<PathBuf>,
    pub retroarch: Option<PathBuf>,
    pub rpcs3: Option<PathBuf>,
    pub sameboy: Option<PathBuf>,
    pub scummvm: Option<PathBuf>,
    pub shadps4: Option<PathBuf>,
    pub steam: Option<PathBuf>,
    pub torzu: Option<PathBuf>,
    pub vita3k: Option<PathBuf>,
    pub xemu: Option<PathBuf>,
    pub xenia: Option<PathBuf>,
    pub yuzu: Option<PathBuf>,

    pub backup_dir: Option<PathBuf>,
}

impl Default for EmulatorPaths {
    fn default() -> Self {
        Self {
            ares: None,
            azahar: None,
            cemu: None,
            citra: None,
            citron: None,
            dolphin: None,
            duckstation: None,
            eden: None,
            flycast: None,
            lutris: None,
            bottles: None,
            mame: None,
            mednafen: None,
            melonds: None,
            mesen: None,
            mgba: None,
            mupen64plus: None,
            nestopia: None,
            pcsx2: None,
            ppsspp: None,
            retroarch: None,
            rpcs3: None,
            sameboy: None,
            scummvm: None,
            shadps4: None,
            steam: None,
            torzu: None,
            vita3k: None,
            xemu: None,
            xenia: None,
            yuzu: None,
            backup_dir: Some(
                dirs::data_local_dir()
                    .map_or_else(|| PathBuf::from("backups"), |d| d.join("pandora/backups")),
            ),
        }
    }
}

/// How backups are made.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupSettings {
    pub default_encrypt: bool,
    pub keep_plaintext: bool,
    pub compression_level: i64,
    pub retention_count: Option<usize>,
    pub exclude_patterns: Vec<String>,
    pub pre_restore_backup: bool,
    #[serde(default)]
    pub steam_mode: SteamMode,
}

impl Default for BackupSettings {
    fn default() -> Self {
        Self {
            default_encrypt: false,
            keep_plaintext: false,
            compression_level: 6,
            retention_count: None,
            exclude_patterns: Vec::new(),
            pre_restore_backup: true,
            steam_mode: SteamMode::Saves,
        }
    }
}

/// How strong the password protection is.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EncryptionSettings {
    pub argon_memory: u32,
    pub argon_iterations: u32,
}

impl Default for EncryptionSettings {
    fn default() -> Self {
        Self {
            argon_memory: 65536,
            argon_iterations: 3,
        }
    }
}

/// How the interface behaves.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct UiSettings {
    pub assume: bool,
    /// Do not use colour in the terminal interface.
    pub no_color: bool,
    /// The launcher the user was last looking at.
    pub last_launcher: Option<String>,
    /// The game the user was last looking at.
    pub last_game: Option<String>,
    /// The color theme. Press `t` in the terminal interface to change it.
    pub theme: ThemeName,
}

/// What to back up for Steam.
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SteamMode {
    /// The save data.
    #[default]
    #[serde(alias = "Saves")]
    Saves,
    /// The installed games.
    #[serde(alias = "Installs")]
    Installs,
}

impl SteamMode {
    /// The name of the mode, the way it is written in the config file.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Saves => "saves",
            Self::Installs => "installs",
        }
    }
}

/// Environment variables that can point at a different config file.
const CONFIG_PATH_VARS: &[&str] = &["PANDORA_CONFIG_PATH", "PANDORA_CONFIG"];

/// The first environment variable in the list that is set to something.
#[must_use]
pub fn env_path(names: &[&str]) -> Option<PathBuf> {
    names.iter().find_map(|name| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    })
}

/// The parts of a setting's path.
///
/// A setting is a table and a name, such as `backup.retention_count`. The
/// `saves` table is different: its names are launcher and game, and they may
/// hold a colon, so everything after `saves.` is the name.
fn key_parts(key: &str) -> Vec<String> {
    let mut parts: Vec<String> = key.split('.').map(str::to_string).collect();

    if parts.first().is_some_and(|first| first == "saves") && parts.len() > 1 {
        let name = parts[1..].join(".");
        parts.truncate(1);
        parts.push(name);
    }

    parts
}

/// The value at a path in a table, such as `backup.retention_count`.
fn value_at<'a>(table: &'a toml::Table, key: &str) -> Option<&'a toml::Value> {
    let parts = key_parts(key);
    let mut parts = parts.iter();

    let mut current = table;
    while let Some(part) = parts.next() {
        let value = current.get(part)?;
        if parts.clone().next().is_none() {
            return Some(value);
        }
        current = value.as_table()?;
    }

    None
}

/// Set the value at a path in a table, making the tables it needs.
fn set_at(table: &mut toml::Table, key: &str, value: toml::Value) -> Result<()> {
    let parts = key_parts(key);

    if parts.is_empty() {
        bail!("A setting needs a name...");
    }

    let mut current = table;

    for part in &parts[..parts.len() - 1] {
        let entry = current
            .entry(part.clone())
            .or_insert_with(|| toml::Value::Table(toml::Table::new()));

        if !entry.is_table() {
            bail!("The setting '{part}' is not a table, so it cannot hold other settings...");
        }

        current = entry
            .as_table_mut()
            .context("The setting is not a table, so it cannot hold other settings...")?;
    }

    current.insert(parts[parts.len() - 1].clone(), value);
    Ok(())
}

/// Remove the value at a path in a table. Returns whether it was there.
fn unset_at(table: &mut toml::Table, key: &str) -> bool {
    let parts = key_parts(key);

    if parts.is_empty() {
        return false;
    }

    let mut current = table;

    for part in &parts[..parts.len() - 1] {
        let Some(value) = current.get_mut(part.as_str()) else {
            return false;
        };
        let Some(table) = value.as_table_mut() else {
            return false;
        };
        current = table;
    }

    current.remove(parts[parts.len() - 1].as_str()).is_some()
}

/// Where Steam keeps its files on this system.
///
/// This is only a starting point for the settings file. Pandora looks in the
/// usual places as well, so a wrong guess here does no harm.
fn default_steam_path() -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        dirs::home_dir().map(|h| h.join(".local/share/Steam"))
    }

    #[cfg(target_os = "macos")]
    {
        dirs::home_dir().map(|h| h.join("Library/Application Support/Steam"))
    }

    #[cfg(target_os = "windows")]
    {
        None
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        dirs::home_dir().map(|h| h.join(".local/share/Steam"))
    }
}

#[cfg(test)]
mod tests {
    use super::set_at;

    #[test]
    fn setting_under_a_scalar_does_not_destroy_the_scalar() {
        let mut table = toml::Table::new();
        table.insert("backup".to_string(), toml::Value::String("oops".into()));
        let error = set_at(
            &mut table,
            "backup.retention_count",
            toml::Value::Integer(3),
        );
        assert!(error.is_err());
        assert_eq!(
            table.get("backup").and_then(toml::Value::as_str),
            Some("oops"),
            "the scalar must be left alone"
        );
    }

    #[test]
    fn setting_under_a_new_table_works() {
        let mut table = toml::Table::new();
        set_at(
            &mut table,
            "backup.retention_count",
            toml::Value::Integer(3),
        )
        .unwrap();
        assert_eq!(
            table
                .get("backup")
                .and_then(|v| v.as_table())
                .and_then(|t| t.get("retention_count"))
                .and_then(toml::Value::as_integer),
            Some(3)
        );
    }
}
