use anyhow::{Context, Result};
use dirs::home_dir;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// Override paths for emulators
    pub paths: EmulatorPaths,

    /// Backup behavior settings
    pub backup: BackupSettings,

    /// Default encryption settings
    pub encryption: EncryptionSettings,

    /// TUI/CLI preferences
    pub ui: UiSettings,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct EmulatorPaths {
    pub cemu: Option<PathBuf>,
    pub citra: Option<PathBuf>,
    pub citron: Option<PathBuf>,
    pub dolphin: Option<PathBuf>,
    pub pcsx2: Option<PathBuf>,
    pub shadps4: Option<PathBuf>,
    pub steam: Option<PathBuf>,
    pub torzu: Option<PathBuf>,
    pub yuzu: Option<PathBuf>,

    /// Override default backup storage location
    /// Default: ~/.local/share/pandora/backups (Linux)
    pub backup_dir: Option<PathBuf>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct BackupSettings {
    /// Always encrypt backups unless --no-encrypt specified
    #[serde(default)]
    pub default_encrypt: bool,

    /// Keep plaintext copy after encryption (safer but uses more space)
    #[serde(default)]
    pub keep_plaintext: bool,

    /// Compression level 1-9 (default: 6)
    #[serde(default = "default_compression")]
    pub compression_level: u32,

    /// Maximum backups to keep per game (oldest auto-deleted). None = unlimited
    pub retention_count: Option<usize>,

    /// Files/patterns to exclude from backups
    #[serde(default)]
    pub exclude_patterns: Vec<String>,

    /// Create safety backup before restore (default: true)
    #[serde(default = "true_value")]
    pub pre_restore_backup: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct EncryptionSettings {
    /// Path to file containing default password (optional, use with caution!)
    /// If set, will use this instead of prompting
    pub password_file: Option<PathBuf>,

    /// Argon2 memory cost (KB). Default: 65536
    #[serde(default = "default_argon_memory")]
    pub argon_memory: u32,

    /// Argon2 iterations. Default: 3
    #[serde(default = "default_argon_iterations")]
    pub argon_iterations: u32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct UiSettings {
    /// Confirm destructive actions without prompting
    #[serde(default)]
    pub assume: bool,

    /// Default launcher to pre-select in TUI (optional)
    pub default_launcher: Option<String>,

    /// Disable colored output
    #[serde(default)]
    pub no_color: bool,
}

fn default_compression() -> u32 {
    6
}
fn true_value() -> bool {
    true
}
fn default_argon_memory() -> u32 {
    65536
}
fn default_argon_iterations() -> u32 {
    3
}

impl Config {
    /// Load config from standard location or env override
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

    fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let content = std::fs::read_to_string(path.as_ref())
            .with_context(|| format!("Failed to read config file: {}", path.as_ref().display()))?;

        let config: Config = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path.as_ref().display()))?;

        Ok(config)
    }

    /// Save example config to disk.
    pub fn save_example(path: impl AsRef<std::path::Path>) -> Result<()> {
        let path = path.as_ref();
        let home = home_dir().unwrap_or_else(|| PathBuf::from("~"));

        let example = Config {
            paths: EmulatorPaths {
                citra: Some(home.join(".local/share/citra-emu")),
                yuzu: Some(home.join(".local/share/yuzu")),
                ..Default::default()
            },
            backup: BackupSettings {
                default_encrypt: false,
                retention_count: Some(20),
                exclude_patterns: vec!["*.tmp".to_string(), "cache/*".to_string()],
                ..Default::default()
            },
            ..Default::default()
        };

        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, toml::to_string_pretty(&example)?)?;
        Ok(())
    }

    /// Get path for specific launcher, checking env first, then config
    pub fn get_launcher_path(&self, launcher: crate::cli::Launcher) -> Option<PathBuf> {
        use crate::cli::Launcher;

        let env_var = match launcher {
            Launcher::Cemu => "CEMU_PATH",
            Launcher::Citra => "CITRA_PATH",
            Launcher::Citron => "CITRON_PATH",
            Launcher::Dolphin => "DOLPHIN_PATH",
            Launcher::Pcsx2 => "PCSX2_PATH",
            Launcher::Shadps4 => "SHADPS4_PATH",
            Launcher::Steam => "STEAM_PATH",
            Launcher::Torzu => "TORZU_PATH",
            Launcher::Yuzu => "YUZU_PATH",
        };

        if let Ok(path) = std::env::var(env_var) {
            return Some(PathBuf::from(path));
        }

        match launcher {
            Launcher::Cemu => self.paths.cemu.clone(),
            Launcher::Citra => self.paths.citra.clone(),
            Launcher::Citron => self.paths.citron.clone(),
            Launcher::Dolphin => self.paths.dolphin.clone(),
            Launcher::Pcsx2 => self.paths.pcsx2.clone(),
            Launcher::Shadps4 => self.paths.shadps4.clone(),
            Launcher::Steam => self.paths.steam.clone(),
            Launcher::Torzu => self.paths.torzu.clone(),
            Launcher::Yuzu => self.paths.yuzu.clone(),
        }
    }

    /// Get backup directory (env > config > default).
    pub fn get_backup_dir(&self) -> Option<PathBuf> {
        std::env::var("PANDORA_BACKUP_DIR")
            .ok()
            .map(PathBuf::from)
            .or_else(|| self.paths.backup_dir.clone())
    }
}
