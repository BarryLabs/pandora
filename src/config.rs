//! Configuration loading and emulator path resolution.

use crate::titledb::TitleDb;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Top-level application configuration.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub paths: EmulatorPaths,
    #[serde(default)]
    pub backup: BackupSettings,
    #[serde(default)]
    pub encryption: EncryptionSettings,
    #[serde(default)]
    pub ui: UiSettings,
    #[serde(skip)]
    pub title_db: Option<TitleDb>,
}

/// Emulator and backup directory overrides.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct EmulatorPaths {
    pub azahar: Option<PathBuf>,
    pub cemu: Option<PathBuf>,
    pub citra: Option<PathBuf>,
    pub citron: Option<PathBuf>,
    pub dolphin: Option<PathBuf>,
    pub duckstation: Option<PathBuf>,
    pub flycast: Option<PathBuf>,
    pub melonds: Option<PathBuf>,
    pub mgba: Option<PathBuf>,
    pub mupen64plus: Option<PathBuf>,
    pub pcsx2: Option<PathBuf>,
    pub ppsspp: Option<PathBuf>,
    pub rpcs3: Option<PathBuf>,
    pub shadps4: Option<PathBuf>,
    pub steam: Option<PathBuf>,
    pub torzu: Option<PathBuf>,
    pub xemu: Option<PathBuf>,
    pub xenia: Option<PathBuf>,
    pub yuzu: Option<PathBuf>,

    pub backup_dir: Option<PathBuf>,
}

impl Default for EmulatorPaths {
    fn default() -> Self {
        Self {
            azahar: None,
            cemu: None,
            citra: None,
            citron: None,
            dolphin: None,
            duckstation: None,
            flycast: None,
            melonds: None,
            mgba: None,
            mupen64plus: None,
            pcsx2: None,
            ppsspp: None,
            rpcs3: None,
            shadps4: None,
            steam: None,
            torzu: None,
            xemu: None,
            xenia: None,
            yuzu: None,
            backup_dir: Some(
                dirs::data_local_dir()
                    .map(|d| d.join("pandora/backups"))
                    .unwrap_or_else(|| PathBuf::from("backups")),
            ),
        }
    }
}

/// Backup behavior settings.
#[derive(Debug, Serialize, Deserialize)]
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

/// Encryption parameters for password-protected backups.
#[derive(Debug, Serialize, Deserialize)]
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

/// UI behavior settings.
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct UiSettings {
    pub assume: bool,
}

/// Controls how Steam is handled.
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SteamMode {
    /// Back up actual save data under userdata/ and Proton prefixes.
    #[default]
    #[serde(alias = "Saves")]
    Saves,
    /// Back up game installation directories.
    #[serde(alias = "Installs")]
    Installs,
}

impl Config {
    /// Resolve the active configuration file path.
    ///
    /// Honors the `PANDORA_CONFIG` environment variable, then falls back to the
    /// platform-specific config directory (`<config_dir>/pandora/config.toml`).
    pub fn path() -> Result<PathBuf> {
        if let Ok(config_path) = std::env::var("PANDORA_CONFIG") {
            return Ok(PathBuf::from(config_path));
        }

        let config_dir = dirs::config_dir()
            .context("Could not find config directory...")?
            .join("pandora");

        Ok(config_dir.join("config.toml"))
    }

    /// Load the configuration from the standard location or `PANDORA_CONFIG`.
    pub fn load() -> Result<Self> {
        if let Ok(config_path) = std::env::var("PANDORA_CONFIG") {
            return Self::from_file(&config_path).with_context(|| {
                format!(
                    "Failed to load config from PANDORA_CONFIG: {}...",
                    config_path
                )
            });
        }

        let config_dir = dirs::config_dir()
            .context("Could not find config directory...")?
            .join("pandora");

        let config_path = config_dir.join("config.toml");

        if config_path.exists() {
            Self::from_file(&config_path)
        } else {
            Ok(Self::default())
        }
    }

    /// Load a configuration from a TOML file.
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let content = std::fs::read_to_string(path.as_ref()).with_context(|| {
            format!("Failed to read config file: {}...", path.as_ref().display())
        })?;

        let mut config: Config = toml::from_str(&content).with_context(|| {
            format!(
                "Failed to parse config file: {}...",
                path.as_ref().display()
            )
        })?;

        config.load_title_db()?;
        Ok(config)
    }

    fn load_title_db(&mut self) -> Result<()> {
        let path = Self::path()?
            .parent()
            .context("Invalid config path...")?
            .join("titles.toml");
        self.title_db = Some(crate::titledb::load(&path)?);
        Ok(())
    }

    /// Write a minimal example config file to the given path.
    pub fn save_example(path: impl AsRef<std::path::Path>) -> Result<()> {
        let path = path.as_ref();
        let home = dirs::home_dir().context("Could not determine home directory...")?;

        let example = Config {
            paths: EmulatorPaths {
                steam: Some(home.join(".local/share/Steam")),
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

    /// Resolve the active data directory for a launcher, honoring its env var first.
    pub fn get_launcher_path(&self, launcher: crate::cli::Launcher) -> Option<PathBuf> {
        use crate::cli::Launcher;

        let env_var = match launcher {
            Launcher::Azahar => "AZAHAR_PATH",
            Launcher::Cemu => "CEMU_PATH",
            Launcher::Citra => "CITRA_PATH",
            Launcher::Citron => "CITRON_PATH",
            Launcher::Dolphin => "DOLPHIN_PATH",
            Launcher::Duckstation => "DUCKSTATION_PATH",
            Launcher::Flycast => "FLYCAST_PATH",
            Launcher::MelonDS => "MELONDS_PATH",
            Launcher::Mgba => "MGBA_PATH",
            Launcher::Mupen64Plus => "MUPEN64PLUS_PATH",
            Launcher::Pcsx2 => "PCSX2_PATH",
            Launcher::Ppsspp => "PPSSPP_PATH",
            Launcher::Rpcs3 => "RPCS3_PATH",
            Launcher::Shadps4 => "SHADPS4_PATH",
            Launcher::Steam => "STEAM_PATH",
            Launcher::Torzu => "TORZU_PATH",
            Launcher::Xemu => "XEMU_PATH",
            Launcher::Xenia => "XENIA_PATH",
            Launcher::Yuzu => "YUZU_PATH",
        };

        if let Ok(path) = std::env::var(env_var) {
            return Some(PathBuf::from(path));
        }

        match launcher {
            Launcher::Azahar => self.paths.azahar.clone(),
            Launcher::Cemu => self.paths.cemu.clone(),
            Launcher::Citra => self.paths.citra.clone(),
            Launcher::Citron => self.paths.citron.clone(),
            Launcher::Dolphin => self.paths.dolphin.clone(),
            Launcher::Duckstation => self.paths.duckstation.clone(),
            Launcher::Flycast => self.paths.flycast.clone(),
            Launcher::MelonDS => self.paths.melonds.clone(),
            Launcher::Mgba => self.paths.mgba.clone(),
            Launcher::Mupen64Plus => self.paths.mupen64plus.clone(),
            Launcher::Pcsx2 => self.paths.pcsx2.clone(),
            Launcher::Ppsspp => self.paths.ppsspp.clone(),
            Launcher::Rpcs3 => self.paths.rpcs3.clone(),
            Launcher::Shadps4 => self.paths.shadps4.clone(),
            Launcher::Steam => self.paths.steam.clone(),
            Launcher::Torzu => self.paths.torzu.clone(),
            Launcher::Xemu => self.paths.xemu.clone(),
            Launcher::Xenia => self.paths.xenia.clone(),
            Launcher::Yuzu => self.paths.yuzu.clone(),
        }
    }
}
