//! The types the interface keeps: what a job reports, what a scan found, and
//! the operations waiting on a password.

use std::collections::BTreeMap;

use super::{PathBuf, Receiver, Row};

/// What the app is showing.
pub enum Screen {
    /// The overview.
    Dashboard,
}

/// What is being worked out on another thread.
pub struct Job {
    /// What the work is, for the user to read.
    pub label: String,
    /// The result, when it is ready.
    pub receiver: Receiver<JobResult>,
}

/// The result of a background job.
pub enum JobResult {
    /// The scan finished.
    Scan((Summary, Vec<Row>)),
    /// A backup or restore finished, with a message for the user.
    Action(String),
    /// The job failed. The message says why, and is safe to show.
    Failed(String),
}

/// What the scan found.
#[derive(Debug, Default, Clone)]
pub struct Summary {
    /// The launchers that have saves.
    pub launchers: Vec<(String, usize)>,
    /// How many games each launcher has, and how many are backed up.
    /// Worked out once when the scan finishes, so drawing never has to walk
    /// every row again.
    pub by_launcher: BTreeMap<String, (usize, usize)>,
    /// How many games there are.
    pub games: usize,
}

/// An operation that needs a password before it can run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingAction {
    Backup,
    BackupAll,
    Restore,
}

/// Shown when a backup or restore is asked for and no game is picked, such as
/// when the search matches nothing.
pub(super) const NO_GAME_PICKED: &str = "Pick a game first.";

/// Why a backup folder was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum BackupDirError {
    /// Nothing was typed.
    Empty,
    /// A relative path would be resolved against wherever Pandora was started.
    NotAbsolute,
    /// The path holds a character that is never valid in a path.
    InvalidCharacter,
}

impl std::fmt::Display for BackupDirError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "Type the folder the backups go in."),
            Self::NotAbsolute => write!(
                f,
                "Use the full path to the folder, starting from the root of the disk."
            ),
            Self::InvalidCharacter => {
                write!(f, "The folder name holds a character that is not allowed.")
            }
        }
    }
}

/// Check a typed backup folder. A folder is only accepted when it is absolute,
/// so the backups never land somewhere that depends on where the app was
/// started from.
pub fn validate_backup_dir(typed: &str) -> Result<PathBuf, BackupDirError> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Err(BackupDirError::Empty);
    }
    if typed.contains('\0') {
        return Err(BackupDirError::InvalidCharacter);
    }

    let path = PathBuf::from(typed);
    if !path.is_absolute() {
        return Err(BackupDirError::NotAbsolute);
    }
    Ok(path)
}
