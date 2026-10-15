//! Configuration loading and emulator path resolution.

use crate::titledb::TitleDb;
use crate::tui::theme::ThemeName;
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
    pub ares: Option<PathBuf>,
    pub azahar: Option<PathBuf>,
    pub cemu: Option<PathBuf>,
    pub citra: Option<PathBuf>,
    pub citron: Option<PathBuf>,
    pub dolphin: Option<PathBuf>,
    pub duckstation: Option<PathBuf>,
    pub flycast: Option<PathBuf>,
    pub lutris: Option<PathBuf>,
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
            flycast: None,
            lutris: None,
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
    /// Color theme for the TUI. Changed with `t` in the TUI.
    pub theme: ThemeName,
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

/// Environment variables that override the config file location, newest first.
const CONFIG_PATH_VARS: &[&str] = &["PANDORA_CONFIG_PATH", "PANDORA_CONFIG"];

/// Return the first set, non-empty path from a list of environment variables.
///
/// The current name comes first. Older names are kept as fallbacks so existing
/// setups keep working.
pub fn env_path(names: &[&str]) -> Option<PathBuf> {
    names.iter().find_map(|name| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    })
}

impl Config {
    /// Resolve the active configuration file path.
    ///
    /// Honors the `PANDORA_CONFIG_PATH` environment variable, then falls back to the
    /// platform-specific config directory (`<config_dir>/pandora/config.toml`).
    pub fn path() -> Result<PathBuf> {
        if let Some(config_path) = env_path(CONFIG_PATH_VARS) {
            return Ok(config_path);
        }

        let config_dir = dirs::config_dir()
            .context("Could not find config directory...")?
            .join("pandora");

        Ok(config_dir.join("config.toml"))
    }

    /// Load the configuration from the standard location or `PANDORA_CONFIG_PATH`.
    pub fn load() -> Result<Self> {
        if let Some(config_path) = env_path(CONFIG_PATH_VARS) {
            return Self::from_file(&config_path).with_context(|| {
                format!(
                    "Failed to load config from PANDORA_CONFIG_PATH: {}...",
                    config_path.display()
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

    /// Save the TUI theme to the active config file.
    ///
    /// Only `ui.theme` is changed. Other keys already in the file are kept as
    /// they are, and defaults are not written out. Comments and formatting are
    /// not kept, because the file is rewritten from its parsed contents. The
    /// write goes through a temporary file, so a failed write does not leave a
    /// half-written config behind.
    pub fn save_theme(theme: ThemeName) -> Result<()> {
        let path = Self::path()?;

        let mut table: toml::Table = match std::fs::read_to_string(&path) {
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
        std::fs::rename(&tmp, &path)
            .with_context(|| format!("Failed to replace {}...", path.display()))?;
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
            Launcher::Ares => "ARES_PATH",
            Launcher::Azahar => "AZAHAR_PATH",
            Launcher::Cemu => "CEMU_PATH",
            Launcher::Citra => "CITRA_PATH",
            Launcher::Citron => "CITRON_PATH",
            Launcher::Dolphin => "DOLPHIN_PATH",
            Launcher::Duckstation => "DUCKSTATION_PATH",
            Launcher::Flycast => "FLYCAST_PATH",
            Launcher::Lutris => "LUTRIS_PATH",
            Launcher::Mame => "MAME_PATH",
            Launcher::Mednafen => "MEDNAFEN_PATH",
            Launcher::MelonDS => "MELONDS_PATH",
            Launcher::Mesen => "MESEN_PATH",
            Launcher::Mgba => "MGBA_PATH",
            Launcher::Mupen64Plus => "MUPEN64PLUS_PATH",
            Launcher::Nestopia => "NESTOPIA_PATH",
            Launcher::Pcsx2 => "PCSX2_PATH",
            Launcher::Ppsspp => "PPSSPP_PATH",
            Launcher::RetroArch => "RETROARCH_PATH",
            Launcher::Rpcs3 => "RPCS3_PATH",
            Launcher::SameBoy => "SAMEBOY_PATH",
            Launcher::ScummVm => "SCUMMVM_PATH",
            Launcher::Shadps4 => "SHADPS4_PATH",
            Launcher::Steam => "STEAM_PATH",
            Launcher::Torzu => "TORZU_PATH",
            Launcher::Vita3k => "VITA3K_PATH",
            Launcher::Xemu => "XEMU_PATH",
            Launcher::Xenia => "XENIA_PATH",
            Launcher::Yuzu => "YUZU_PATH",
        };

        if let Ok(path) = std::env::var(env_var) {
            return Some(PathBuf::from(path));
        }

        match launcher {
            Launcher::Ares => self.paths.ares.clone(),
            Launcher::Azahar => self.paths.azahar.clone(),
            Launcher::Cemu => self.paths.cemu.clone(),
            Launcher::Citra => self.paths.citra.clone(),
            Launcher::Citron => self.paths.citron.clone(),
            Launcher::Dolphin => self.paths.dolphin.clone(),
            Launcher::Duckstation => self.paths.duckstation.clone(),
            Launcher::Flycast => self.paths.flycast.clone(),
            Launcher::Lutris => self.paths.lutris.clone(),
            Launcher::Mame => self.paths.mame.clone(),
            Launcher::Mednafen => self.paths.mednafen.clone(),
            Launcher::MelonDS => self.paths.melonds.clone(),
            Launcher::Mesen => self.paths.mesen.clone(),
            Launcher::Mgba => self.paths.mgba.clone(),
            Launcher::Mupen64Plus => self.paths.mupen64plus.clone(),
            Launcher::Nestopia => self.paths.nestopia.clone(),
            Launcher::Pcsx2 => self.paths.pcsx2.clone(),
            Launcher::Ppsspp => self.paths.ppsspp.clone(),
            Launcher::RetroArch => self.paths.retroarch.clone(),
            Launcher::Rpcs3 => self.paths.rpcs3.clone(),
            Launcher::SameBoy => self.paths.sameboy.clone(),
            Launcher::ScummVm => self.paths.scummvm.clone(),
            Launcher::Shadps4 => self.paths.shadps4.clone(),
            Launcher::Steam => self.paths.steam.clone(),
            Launcher::Torzu => self.paths.torzu.clone(),
            Launcher::Vita3k => self.paths.vita3k.clone(),
            Launcher::Xemu => self.paths.xemu.clone(),
            Launcher::Xenia => self.paths.xenia.clone(),
            Launcher::Yuzu => self.paths.yuzu.clone(),
        }
    }
}
