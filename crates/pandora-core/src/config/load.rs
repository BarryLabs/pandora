//! Finding the config file, loading it, and resolving where each emulator keeps its saves.

use super::{CONFIG_PATH_VARS, Config, Context, PathBuf, Result, bail, env_path};

impl Config {
    /// Where the config file is.
    pub fn path() -> Result<PathBuf> {
        if let Some(config_path) = env_path(CONFIG_PATH_VARS) {
            return Ok(config_path);
        }

        let config_dir = dirs::config_dir()
            .context("Could not find config directory...")?
            .join("pandora");

        Ok(config_dir.join("config.toml"))
    }

    /// Load the config file, or use the defaults if there is none.
    pub fn load() -> Result<Self> {
        let config_path = Self::path()?;

        if !config_path.exists() {
            if env_path(CONFIG_PATH_VARS).is_some() {
                bail!("Config file not found: {}...", config_path.display());
            }

            let mut config = Self::default();
            config.load_title_db(config_path.parent())?;
            return Ok(config);
        }

        Self::from_file(&config_path)
            .with_context(|| format!("Failed to load config from {}...", config_path.display()))
    }

    /// Load settings, applying command-line overrides.
    ///
    /// A missing `--config` path is an error, while the default config file
    /// may be absent. `--backup-dir` and `--no-color` override what the file
    /// says for this run only.
    pub fn load_with_overrides(
        config_path: Option<&std::path::Path>,
        backup_dir: Option<&std::path::Path>,
        no_color: bool,
    ) -> Result<Self> {
        let mut config = match config_path {
            Some(path) => Self::from_file(path).with_context(|| {
                format!(
                    "Could not load the settings file {}. Fix it, or remove it to use the defaults...",
                    path.display()
                )
            })?,
            None => Self::load().context(
                "Could not load configuration. Fix or remove the config file, \
             or run `pandora config` to see its location.",
            )?,
        };

        if let Some(dir) = backup_dir {
            config.paths.backup_dir = Some(dir.to_path_buf());
        }
        if no_color {
            config.ui.no_color = true;
        }

        Ok(config)
    }

    /// Load a config file.
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let path = path.as_ref();
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}...", path.display()))?;

        let mut config: Self = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}...", path.display()))?;

        config.source = Some(path.to_path_buf());
        config.load_title_db(path.parent())?;
        Ok(config)
    }

    /// Load the title database next to the config file.
    fn load_title_db(&mut self, dir: Option<&std::path::Path>) -> Result<()> {
        let Some(dir) = dir else {
            self.title_db = Some(crate::titledb::TitleDb::default());
            return Ok(());
        };

        let toml_path = dir.join("titles.toml");
        let json_path = dir.join("titles.json");

        let db = if toml_path.is_file() {
            crate::titledb::load(&toml_path)?
        } else if json_path.is_file() {
            crate::titledb::load(&json_path)?
        } else {
            crate::titledb::TitleDb::default()
        };

        self.title_db = Some(db);
        Ok(())
    }

    /// Where a launcher's saves are, if the user has said.
    #[must_use]
    pub fn get_launcher_path(&self, launcher: crate::cli::Launcher) -> Option<PathBuf> {
        use crate::cli::Launcher;

        let env_var = match launcher {
            Launcher::Ares => "ARES_PATH",
            Launcher::Azahar => "AZAHAR_PATH",
            Launcher::Bottles => "BOTTLES_PATH",
            Launcher::Cemu => "CEMU_PATH",
            Launcher::Citra => "CITRA_PATH",
            Launcher::Citron => "CITRON_PATH",
            Launcher::Dolphin => "DOLPHIN_PATH",
            Launcher::Duckstation => "DUCKSTATION_PATH",
            Launcher::Eden => "EDEN_PATH",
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
            Launcher::Eden => self.paths.eden.clone(),
            Launcher::Flycast => self.paths.flycast.clone(),
            Launcher::Lutris => self.paths.lutris.clone(),
            Launcher::Bottles => self.paths.bottles.clone(),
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

    /// Where these settings came from.
    pub fn source_path(&self) -> Result<PathBuf> {
        self.source.clone().map_or_else(Self::path, Ok)
    }
}

#[cfg(test)]
mod tests {
    use super::Config;
    use std::path::Path;

    #[test]
    fn overrides_apply_only_to_the_loaded_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[paths]\nbackup_dir = \"/original\"\n").unwrap();

        let config =
            Config::load_with_overrides(Some(&path), Some(Path::new("/override")), true).unwrap();
        assert_eq!(config.paths.backup_dir.unwrap(), Path::new("/override"));
        assert!(config.ui.no_color);
        assert_eq!(config.source.as_deref(), Some(path.as_path()));
    }

    #[test]
    fn a_missing_explicit_settings_path_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing.toml");
        assert!(Config::load_with_overrides(Some(&missing), None, false).is_err());
    }
}
