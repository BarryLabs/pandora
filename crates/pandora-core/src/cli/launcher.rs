//! The launchers and emulators Pandora knows, and what each one is called.

use crate::Game;
use crate::config::Config;
use anyhow::Result;
use std::path::PathBuf;

/// Every launcher Pandora knows about.
///
/// This is here so the interfaces can walk them without needing the command
/// line's own tools.
#[must_use]
pub fn all_launchers() -> Vec<Launcher> {
    Launcher::ALL.to_vec()
}

/// The launchers and emulators Pandora knows about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Launcher {
    Ares,
    Azahar,
    Bottles,
    Cemu,
    Citra,
    Citron,
    Dolphin,
    Duckstation,
    Eden,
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
    /// Every launcher Pandora knows about, in the order they are listed.
    pub const ALL: [Self; 31] = [
        Self::Ares,
        Self::Azahar,
        Self::Bottles,
        Self::Cemu,
        Self::Citra,
        Self::Citron,
        Self::Dolphin,
        Self::Duckstation,
        Self::Eden,
        Self::Flycast,
        Self::Lutris,
        Self::Mame,
        Self::Mednafen,
        Self::MelonDS,
        Self::Mesen,
        Self::Mgba,
        Self::Mupen64Plus,
        Self::Nestopia,
        Self::Pcsx2,
        Self::Ppsspp,
        Self::RetroArch,
        Self::Rpcs3,
        Self::SameBoy,
        Self::ScummVm,
        Self::Shadps4,
        Self::Steam,
        Self::Torzu,
        Self::Vita3k,
        Self::Xemu,
        Self::Xenia,
        Self::Yuzu,
    ];

    /// The name this launcher is written by on the command line.
    ///
    /// [`Launcher::label`] is the name for people to read, which keeps the
    /// spelling the launcher itself uses.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Ares => "ares",
            Self::Azahar => "azahar",
            Self::Bottles => "bottles",
            Self::Cemu => "cemu",
            Self::Citra => "citra",
            Self::Citron => "citron",
            Self::Dolphin => "dolphin",
            Self::Duckstation => "duckstation",
            Self::Eden => "eden",
            Self::Flycast => "flycast",
            Self::Lutris => "lutris",
            Self::Mame => "mame",
            Self::Mednafen => "mednafen",
            Self::MelonDS => "melonds",
            Self::Mesen => "mesen",
            Self::Mgba => "mgba",
            Self::Mupen64Plus => "mupen64plus",
            Self::Nestopia => "nestopia",
            Self::Pcsx2 => "pcsx2",
            Self::Ppsspp => "ppsspp",
            Self::RetroArch => "retroarch",
            Self::Rpcs3 => "rpcs3",
            Self::SameBoy => "sameboy",
            Self::ScummVm => "scummvm",
            Self::Shadps4 => "shadps4",
            Self::Steam => "steam",
            Self::Torzu => "torzu",
            Self::Vita3k => "vita3k",
            Self::Xemu => "xemu",
            Self::Xenia => "xenia",
            Self::Yuzu => "yuzu",
        }
    }
}

impl std::fmt::Display for Launcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.slug())
    }
}

impl std::str::FromStr for Launcher {
    type Err = String;

    /// A launcher, from the name it is written by, ignoring case.
    fn from_str(text: &str) -> std::result::Result<Self, Self::Err> {
        let text = text.trim();
        Self::ALL
            .iter()
            .copied()
            .find(|launcher| launcher.slug().eq_ignore_ascii_case(text))
            .ok_or_else(|| format!("'{text}' is not a launcher Pandora knows"))
    }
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
            Self::Eden => "Eden",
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

impl Launcher {
    /// True if this launcher uses IDs instead of names for its game folders.
    #[must_use]
    pub const fn uses_title_db(self) -> bool {
        matches!(self, Self::Eden | Self::Yuzu | Self::Citron | Self::Torzu)
    }

    /// The ID part of a game name, for launchers that use IDs.
    #[must_use]
    pub fn raw_id_from_name(self, name: &str) -> Option<&str> {
        if !self.uses_title_db() {
            return None;
        }

        match self {
            Self::Eden | Self::Yuzu | Self::Citron | Self::Torzu => name
                .strip_prefix("Switch_")
                .or_else(|| {
                    name.rsplit_once('[')
                        .and_then(|(_, id)| id.strip_suffix(']'))
                })
                .filter(|id| is_title_id(id)),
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
            Self::Eden => launchers::probe::<launchers::eden::Eden>(config),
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
            Self::Eden => launchers::get_save_location::<launchers::eden::Eden>(config),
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
            Self::Eden => launchers::find_games::<launchers::eden::Eden>(config),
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

        if let Some(game) = games
            .iter_mut()
            .find(|game| game.name.eq_ignore_ascii_case(name))
        {
            game.save_path.clone_from(path);
            continue;
        }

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

/// A Nintendo Switch title ID is sixteen hexadecimal digits.
fn is_title_id(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::Launcher;

    #[test]
    fn bracketed_title_ids_must_be_hex() {
        assert_eq!(
            Launcher::Eden.raw_id_from_name("Hades [0100F2C0115B6000]"),
            Some("0100F2C0115B6000")
        );
        assert_eq!(
            Launcher::Eden.raw_id_from_name("Switch_0100F2C0115B6000"),
            Some("0100F2C0115B6000")
        );
        assert_eq!(Launcher::Eden.raw_id_from_name("Hades [DLC]"), None);
        assert_eq!(
            Launcher::Eden.raw_id_from_name("Hades [0100F2C0115B60ZZ]"),
            None
        );
    }
}
