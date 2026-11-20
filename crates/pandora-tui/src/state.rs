//! The state the terminal interface keeps.

/// The screen that is being shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// An overview of everything.
    Dashboard,
    /// The launchers Pandora found.
    Launchers,
    /// The games of one launcher.
    Games,
    /// What can be done with a game.
    Actions,
}

/// Something that can be done with a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Make a backup.
    Backup,
    /// Restore the newest backup.
    RestoreLatest,
    /// Pick a backup to restore.
    RestoreSpecific,
    /// Check that the backups are still good.
    Verify,
}

impl Action {
    /// Every action, in the order they are shown.
    pub const ALL: [Self; 4] = [
        Self::Backup,
        Self::RestoreLatest,
        Self::RestoreSpecific,
        Self::Verify,
    ];

    /// The name of the action.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Backup => "Backup",
            Self::RestoreLatest => "Restore Latest",
            Self::RestoreSpecific => "Browse Backups",
            Self::Verify => "Verify Backups",
        }
    }

    /// The key that picks the action.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Backup => "1",
            Self::RestoreLatest => "2",
            Self::RestoreSpecific => "3",
            Self::Verify => "4",
        }
    }

    /// The icon of the action.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Backup => "💾",
            Self::RestoreLatest => "📂",
            Self::RestoreSpecific => "📋",
            Self::Verify => "🔍",
        }
    }
}

/// The popup that is being shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PopupMode {
    /// No popup.
    None,
    /// Asking for a password to lock a backup.
    Encrypt,
    /// Asking for a password to unlock a backup.
    Decrypt,
    /// Picking a backup.
    SelectBackup,
    /// Asking whether a backup should be locked.
    ConfirmEncrypt,
    /// Asking to go ahead with something.
    Confirm { action: Action },
    /// Saying what happened.
    Result { message: String, is_error: bool },
}

/// The kind of message that is being shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageType {
    /// Something to say.
    Info,
    /// Something went wrong.
    Error,
}

/// The frames of the spinner shown while work is going on.
pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
