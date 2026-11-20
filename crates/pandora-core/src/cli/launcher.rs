//! The launchers and emulators Pandora knows, and what each one is called.

use super::{Config, Game, PathBuf, Result, ValueEnum};

/// Every launcher Pandora knows about.
///
/// This is here so the interfaces can walk them without needing the command
/// line's own tools.
#[must_use]
pub fn all_launchers() -> Vec<Launcher> {
    Launcher::value_variants().to_vec()
}

/// The launchers and emulators Pandora knows about.
#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Eq, PartialOrd, Ord)]
#[value(rename_all = "lower")]
pub enum Launcher {
    Ares,
    Azahar,
    Bottles,
    Cemu,
    Citra,
    Citron,
    Dolphin,
    Duckstation,
    Flycast,
    Lutris,
    Mame,
    Mednafen,
    MelonDS,
    Mesen,
    Mgba,
    Mupen64Plus,
    Nestopia,
    Pcsx2,
    Ppsspp,
    RetroArch,
    Rpcs3,
    SameBoy,
    ScummVm,
    Shadps4,
    Steam,
    Torzu,
    Vita3k,
    Xemu,
    Xenia,
    Yuzu,
}

impl Launcher {
    /// The name of the launcher, as people write it.
    ///
    /// The [`std::fmt::Display`] version is lower case, for the command line.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ares => "ares",
            Self::Azahar => "Azahar",
            Self::Bottles => "Bottles",
            Self::Cemu => "Cemu",
            Self::Citra => "Citra",
            Self::Citron => "Citron",
            Self::Dolphin => "Dolphin",
            Self::Duckstation => "Duckstation",
            Self::Flycast => "Flycast",
            Self::Lutris => "Lutris",
            Self::Mame => "MAME",
            Self::Mednafen => "Mednafen",
            Self::MelonDS => "MelonDS",
            Self::Mesen => "Mesen",
            Self::Mgba => "mGBA",
            Self::Mupen64Plus => "Mupen64Plus",
            Self::Nestopia => "Nestopia",
            Self::Pcsx2 => "PCSX2",
            Self::Ppsspp => "PPSSPP",
            Self::RetroArch => "RetroArch",
            Self::Rpcs3 => "RPCS3",
            Self::SameBoy => "SameBoy",
            Self::ScummVm => "ScummVM",
            Self::Shadps4 => "shadPS4",
            Self::Steam => "Steam",
            Self::Torzu => "Torzu",
            Self::Vita3k => "Vita3K",
            Self::Xemu => "Xemu",
            Self::Xenia => "Xenia",
            Self::Yuzu => "Yuzu",
        }
    }
}

impl std::fmt::Display for Launcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ares => write!(f, "ares"),
            Self::Azahar => write!(f, "azahar"),
            Self::Bottles => write!(f, "bottles"),
            Self::Cemu => write!(f, "cemu"),
            Self::Citra => write!(f, "citra"),
            Self::Citron => write!(f, "citron"),
            Self::Dolphin => write!(f, "dolphin"),
            Self::Duckstation => write!(f, "duckstation"),
            Self::Flycast => write!(f, "flycast"),
            Self::Lutris => write!(f, "lutris"),
            Self::Mame => write!(f, "mame"),
            Self::Mednafen => write!(f, "mednafen"),
            Self::MelonDS => write!(f, "melonds"),
            Self::Mesen => write!(f, "mesen"),
            Self::Mgba => write!(f, "mgba"),
            Self::Mupen64Plus => write!(f, "mupen64plus"),
            Self::Nestopia => write!(f, "nestopia"),
            Self::Pcsx2 => write!(f, "pcsx2"),
            Self::Ppsspp => write!(f, "ppsspp"),
            Self::RetroArch => write!(f, "retroarch"),
            Self::Rpcs3 => write!(f, "rpcs3"),
            Self::SameBoy => write!(f, "sameboy"),
            Self::ScummVm => write!(f, "scummvm"),
            Self::Shadps4 => write!(f, "shadps4"),
            Self::Steam => write!(f, "steam"),
            Self::Torzu => write!(f, "torzu"),
            Self::Vita3k => write!(f, "vita3k"),
            Self::Xemu => write!(f, "xemu"),
            Self::Xenia => write!(f, "xenia"),
            Self::Yuzu => write!(f, "yuzu"),
        }
    }
}

impl Launcher {
    /// True if this launcher uses IDs instead of names for its game folders.
    #[must_use]
    pub const fn uses_title_db(self) -> bool {
        matches!(self, Self::Yuzu | Self::Citron | Self::Torzu)
    }

    /// The ID part of a game name, for launchers that use IDs.
    #[must_use]
    pub fn raw_id_from_name(self, name: &str) -> Option<&str> {
        if !self.uses_title_db() {
            return None;
        }

        match self {
            Self::Yuzu | Self::Citron | Self::Torzu => name.strip_prefix("Switch_").or_else(|| {
                name.rsplit_once('[')
                    .and_then(|(_, id)| id.strip_suffix(']'))
            }),
            _ => None,
        }
    }

    /// Whether this launcher's saves are on this machine, and why not.
    #[must_use]
    pub fn presence(self, config: Option<&Config>) -> crate::launchers::Presence {
        use crate::launchers;
        match self {
            Self::Ares => launchers::probe::<launchers::ares::Ares>(config),
            Self::Azahar => launchers::probe::<launchers::azahar::Azahar>(config),
            Self::Bottles => launchers::probe::<launchers::bottles::Bottles>(config),
            Self::Cemu => launchers::probe::<launchers::cemu::Cemu>(config),
            Self::Citra => launchers::probe::<launchers::citra::Citra>(config),
            Self::Citron => launchers::probe::<launchers::citron::Citron>(config),
            Self::Dolphin => launchers::probe::<launchers::dolphin::Dolphin>(config),
            Self::Duckstation => launchers::probe::<launchers::duckstation::DuckStation>(config),
            Self::Flycast => launchers::probe::<launchers::flycast::Flycast>(config),
            Self::Lutris => launchers::probe::<launchers::lutris::Lutris>(config),
            Self::Mame => launchers::probe::<launchers::mame::Mame>(config),
            Self::Mednafen => launchers::probe::<launchers::mednafen::Mednafen>(config),
            Self::MelonDS => launchers::probe::<launchers::melonds::MelonDs>(config),
            Self::Mesen => launchers::probe::<launchers::mesen::Mesen>(config),
            Self::Mgba => launchers::probe::<launchers::mgba::Mgba>(config),
            Self::Mupen64Plus => launchers::probe::<launchers::mupen64plus::Mupen64Plus>(config),
            Self::Nestopia => launchers::probe::<launchers::nestopia::Nestopia>(config),
            Self::Pcsx2 => launchers::probe::<launchers::pcsx2::Pcsx2>(config),
            Self::Ppsspp => launchers::probe::<launchers::ppsspp::Ppsspp>(config),
            Self::RetroArch => launchers::probe::<launchers::retroarch::RetroArch>(config),
            Self::Rpcs3 => launchers::probe::<launchers::rpcs3::Rpcs3>(config),
            Self::SameBoy => launchers::probe::<launchers::sameboy::SameBoy>(config),
            Self::ScummVm => launchers::probe::<launchers::scummvm::ScummVm>(config),
            Self::Shadps4 => launchers::probe::<launchers::shadps4::Shadps4>(config),
            Self::Steam => launchers::probe::<launchers::steam::Steam>(config),
            Self::Torzu => launchers::probe::<launchers::torzu::Torzu>(config),
            Self::Vita3k => launchers::probe::<launchers::vita3k::Vita3k>(config),
            Self::Xemu => launchers::probe::<launchers::xemu::Xemu>(config),
            Self::Xenia => launchers::probe::<launchers::xenia::Xenia>(config),
            Self::Yuzu => launchers::probe::<launchers::yuzu::Yuzu>(config),
        }
    }

    /// Where this launcher's saves are.
    #[must_use]
    pub fn get_save_location(self, config: Option<&Config>) -> Option<PathBuf> {
        use crate::launchers;
        match self {
            Self::Ares => launchers::get_save_location::<launchers::ares::Ares>(config),
            Self::Azahar => launchers::get_save_location::<launchers::azahar::Azahar>(config),
            Self::Bottles => launchers::get_save_location::<launchers::bottles::Bottles>(config),
            Self::Cemu => launchers::get_save_location::<launchers::cemu::Cemu>(config),
            Self::Citra => launchers::get_save_location::<launchers::citra::Citra>(config),
            Self::Citron => launchers::get_save_location::<launchers::citron::Citron>(config),
            Self::Dolphin => launchers::get_save_location::<launchers::dolphin::Dolphin>(config),
            Self::Duckstation => {
                launchers::get_save_location::<launchers::duckstation::DuckStation>(config)
            }
            Self::Flycast => launchers::get_save_location::<launchers::flycast::Flycast>(config),
            Self::Lutris => launchers::get_save_location::<launchers::lutris::Lutris>(config),
            Self::Mame => launchers::get_save_location::<launchers::mame::Mame>(config),
            Self::Mednafen => launchers::get_save_location::<launchers::mednafen::Mednafen>(config),
            Self::MelonDS => launchers::get_save_location::<launchers::melonds::MelonDs>(config),
            Self::Mesen => launchers::get_save_location::<launchers::mesen::Mesen>(config),
            Self::Mgba => launchers::get_save_location::<launchers::mgba::Mgba>(config),
            Self::Mupen64Plus => {
                launchers::get_save_location::<launchers::mupen64plus::Mupen64Plus>(config)
            }
            Self::Nestopia => launchers::get_save_location::<launchers::nestopia::Nestopia>(config),
            Self::Pcsx2 => launchers::get_save_location::<launchers::pcsx2::Pcsx2>(config),
            Self::Ppsspp => launchers::get_save_location::<launchers::ppsspp::Ppsspp>(config),
            Self::RetroArch => {
                launchers::get_save_location::<launchers::retroarch::RetroArch>(config)
            }
            Self::Rpcs3 => launchers::get_save_location::<launchers::rpcs3::Rpcs3>(config),
            Self::SameBoy => launchers::get_save_location::<launchers::sameboy::SameBoy>(config),
            Self::ScummVm => launchers::get_save_location::<launchers::scummvm::ScummVm>(config),
            Self::Shadps4 => launchers::get_save_location::<launchers::shadps4::Shadps4>(config),
            Self::Steam => launchers::get_save_location::<launchers::steam::Steam>(config),
            Self::Torzu => launchers::get_save_location::<launchers::torzu::Torzu>(config),
            Self::Vita3k => launchers::get_save_location::<launchers::vita3k::Vita3k>(config),
            Self::Xemu => launchers::get_save_location::<launchers::xemu::Xemu>(config),
            Self::Xenia => launchers::get_save_location::<launchers::xenia::Xenia>(config),
            Self::Yuzu => launchers::get_save_location::<launchers::yuzu::Yuzu>(config),
        }
    }

    /// The games this launcher has saves for.
    pub fn find_games(self, config: Option<&Config>) -> Result<Vec<Game>> {
        let mut games = self.find_games_without_overrides(config)?;

        // The settings file has the last word on where the saves are.
        if let Some(config) = config {
            apply_save_overrides(self, &mut games, config);
        }

        Ok(games)
    }

    /// The games this launcher has saves for, without the settings file
    /// changing anything.
    fn find_games_without_overrides(self, config: Option<&Config>) -> Result<Vec<Game>> {
        use crate::launchers;
        match self {
            Self::Ares => launchers::find_games::<launchers::ares::Ares>(config),
            Self::Azahar => launchers::find_games::<launchers::azahar::Azahar>(config),
            Self::Bottles => launchers::find_games::<launchers::bottles::Bottles>(config),
            Self::Cemu => launchers::find_games::<launchers::cemu::Cemu>(config),
            Self::Citra => launchers::find_games::<launchers::citra::Citra>(config),
            Self::Citron => launchers::find_games::<launchers::citron::Citron>(config),
            Self::Dolphin => launchers::find_games::<launchers::dolphin::Dolphin>(config),
            Self::Duckstation => {
                launchers::find_games::<launchers::duckstation::DuckStation>(config)
            }
            Self::Flycast => launchers::find_games::<launchers::flycast::Flycast>(config),
            Self::Lutris => launchers::find_games::<launchers::lutris::Lutris>(config),
            Self::Mame => launchers::find_games::<launchers::mame::Mame>(config),
            Self::Mednafen => launchers::find_games::<launchers::mednafen::Mednafen>(config),
            Self::MelonDS => launchers::find_games::<launchers::melonds::MelonDs>(config),
            Self::Mesen => launchers::find_games::<launchers::mesen::Mesen>(config),
            Self::Mgba => launchers::find_games::<launchers::mgba::Mgba>(config),
            Self::Mupen64Plus => {
                launchers::find_games::<launchers::mupen64plus::Mupen64Plus>(config)
            }
            Self::Nestopia => launchers::find_games::<launchers::nestopia::Nestopia>(config),
            Self::Pcsx2 => launchers::find_games::<launchers::pcsx2::Pcsx2>(config),
            Self::Ppsspp => launchers::find_games::<launchers::ppsspp::Ppsspp>(config),
            Self::RetroArch => launchers::find_games::<launchers::retroarch::RetroArch>(config),
            Self::Rpcs3 => launchers::find_games::<launchers::rpcs3::Rpcs3>(config),
            Self::SameBoy => launchers::find_games::<launchers::sameboy::SameBoy>(config),
            Self::ScummVm => launchers::find_games::<launchers::scummvm::ScummVm>(config),
            Self::Shadps4 => launchers::find_games::<launchers::shadps4::Shadps4>(config),
            Self::Steam => launchers::find_games::<launchers::steam::Steam>(config),
            Self::Torzu => launchers::find_games::<launchers::torzu::Torzu>(config),
            Self::Vita3k => launchers::find_games::<launchers::vita3k::Vita3k>(config),
            Self::Xemu => launchers::find_games::<launchers::xemu::Xemu>(config),
            Self::Xenia => launchers::find_games::<launchers::xenia::Xenia>(config),
            Self::Yuzu => launchers::find_games::<launchers::yuzu::Yuzu>(config),
        }
    }
}

/// Apply the settings that say where a game's saves are.
///
/// A setting is a path, filed under the launcher and the name of the game.
/// It either points at the saves of a game the launcher found, or it adds a
/// game the launcher knows nothing about.
fn apply_save_overrides(launcher: Launcher, games: &mut Vec<Game>, config: &Config) {
    if config.saves.is_empty() {
        return;
    }

    for (key, path) in &config.saves {
        let Some((wanted, name)) = key.split_once(':') else {
            continue;
        };

        if !wanted.eq_ignore_ascii_case(&launcher.to_string()) {
            continue;
        }

        // A game the launcher already found: the setting says where its
        // saves really are.
        if let Some(game) = games
            .iter_mut()
            .find(|game| game.name.eq_ignore_ascii_case(name))
        {
            game.save_path.clone_from(path);
            continue;
        }

        // A game the launcher did not find. It is added, so a game that is
        // not installed can still be restored.
        let name = name.trim();
        if name.is_empty() {
            continue;
        }

        games.push(Game {
            name: name.to_string(),
            save_path: path.clone(),
            files: None,
        });
    }
}
