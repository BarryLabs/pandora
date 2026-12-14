//! The data the interface shows for each game: its status and its numbers.

/// How a game's saves are doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Everything is backed up and nothing has changed.
    Good,
    /// The saves changed since the last backup.
    Changed,
    /// There is no backup at all.
    Missing,
}

impl Status {
    /// The word that goes with it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Good => "backed up",
            Self::Changed => "changed",
            Self::Missing => "no backup",
        }
    }
}

/// One game, as the interface sees it.
#[derive(Debug, Clone)]
pub struct Row {
    /// The launcher it belongs to.
    pub launcher: String,
    /// The core launcher identity, when this is a real discovered game.
    pub launcher_id: Option<pandora_core::cli::Launcher>,
    /// The game itself, when this is a real discovered game. It is kept here
    /// so a backup starts without searching the disk for the game again.
    pub game: Option<pandora_core::Game>,
    /// Whether the newest backup is encrypted.
    pub encrypted: bool,
    /// Its name.
    pub name: String,
    /// How many save files it has.
    pub saves: usize,
    /// How much room the saves take up.
    pub size: u64,
    /// When it was last backed up, if it ever was.
    pub last_backup: Option<String>,
    /// How its saves are doing.
    pub status: Status,
}
