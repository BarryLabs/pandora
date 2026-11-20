//! The types the terminal interface keeps: jobs, the dashboard, and what a launcher
//! or a game looks like on screen.

use super::{Config, Launcher, backup, mpsc};

/// The little picture that goes with each launcher.
///
/// The names come from the engine, so there is only one list of launchers.
pub const LAUNCHER_EMOJI: &[(Launcher, &str)] = &[
    (Launcher::Ares, "\u{1F98B}"),
    (Launcher::Azahar, "\u{1F338}"),
    (Launcher::Bottles, "\u{1F3DB}\u{FE0F}"),
    (Launcher::Cemu, "\u{2615}"),
    (Launcher::Citra, "\u{1F47B}"),
    (Launcher::Citron, "\u{1F34B}"),
    (Launcher::Dolphin, "\u{1F42C}"),
    (Launcher::Duckstation, "\u{1F986}"),
    (Launcher::Flycast, "\u{1F300}"),
    (Launcher::Lutris, "\u{1F377}"),
    (Launcher::Mame, "\u{1F3DB}\u{FE0F}"),
    (Launcher::Mednafen, "\u{1F9EA}"),
    (Launcher::MelonDS, "\u{1F349}"),
    (Launcher::Mesen, "\u{1F9ED}"),
    (Launcher::Mgba, "\u{1F3B9}\u{FE0F}"),
    (Launcher::Mupen64Plus, "\u{1F53A}"),
    (Launcher::Nestopia, "\u{1FAB6}"),
    (Launcher::Pcsx2, "\u{1F4C0}"),
    (Launcher::Ppsspp, "\u{1F4F1}"),
    (Launcher::RetroArch, "\u{1F39B}\u{FE0F}"),
    (Launcher::Rpcs3, "\u{1F3AE}"),
    (Launcher::SameBoy, "\u{1F7E9}"),
    (Launcher::ScummVm, "\u{1F920}"),
    (Launcher::Shadps4, "\u{1F3AC}"),
    (Launcher::Steam, "\u{1F682}"),
    (Launcher::Torzu, "\u{1F41F}"),
    (Launcher::Vita3k, "\u{26A1}"),
    (Launcher::Xemu, "\u{274E}"),
    (Launcher::Xenia, "\u{1F7E9}"),
    (Launcher::Yuzu, "\u{1F34A}"),
];

/// The result of a job.
pub enum JobResult {
    /// The work is done, and this is what to say.
    Done(String),
    /// The work failed, and this is what to say.
    Failed(String),
    /// The dashboard numbers are ready.
    Dashboard(Dashboard),
}

/// Work that is going on in the background.
pub struct Job {
    /// What the work is.
    pub label: String,
    /// The result, when it is ready.
    pub receiver: mpsc::Receiver<JobResult>,
    /// Which frame of the spinner to show.
    pub spinner: usize,
}

/// A backup that was deleted and can be put back.
pub struct Trashed {
    /// The launcher it belongs to.
    pub launcher: Launcher,
    /// The game it belongs to.
    pub game: String,
    /// The file name of the backup.
    pub file: String,
}

/// Why a game is on the list of things to look at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    /// The game has no backup at all.
    NoBackup,
    /// The game changed since its last backup.
    Changed,
}

/// A game that wants the user's attention.
#[derive(Clone, Debug)]
pub struct DashboardItem {
    /// The launcher the game belongs to.
    pub launcher: Launcher,
    /// The name of the game.
    pub game: String,
    /// Why it is on the list.
    pub kind: ItemKind,
    /// When the saves were last changed.
    pub changed: Option<std::time::SystemTime>,
}

/// How one launcher is doing.
#[derive(Clone, Debug)]
pub struct LauncherSummary {
    /// The launcher's name.
    pub name: String,
    /// How many games it has.
    pub games: usize,
    /// How many of them have a backup.
    pub backed_up: usize,
}

/// A backup that was made recently.
#[derive(Clone, Debug)]
pub struct RecentBackup {
    /// The game it belongs to.
    pub game: String,
    /// When it was made.
    pub created: String,
}

/// The numbers on the dashboard.
#[derive(Default, Clone, Debug)]
pub struct Dashboard {
    /// How many games Pandora found.
    pub games: usize,
    /// How many backups there are.
    pub backups: usize,
    /// How many games have no backup at all.
    pub without_backup: usize,
    /// How many games changed since their last backup.
    pub changed: usize,
    /// How much room the backups take up.
    pub size: u64,
    /// The games that want the user's attention.
    pub items: Vec<DashboardItem>,
    /// How each launcher is doing.
    pub launchers: Vec<LauncherSummary>,
    /// The backups that were made most recently.
    pub recent: Vec<RecentBackup>,
}

impl Dashboard {
    /// Work the numbers out.
    ///
    /// This reads a lot of folders, so it is done in the background.
    #[must_use]
    pub fn build(config: &Config, launchers: &[(Launcher, String)]) -> Self {
        let mut dashboard = Self::default();
        let mut recent: Vec<RecentBackup> = Vec::new();
        let statuses = backup::status::discover(config).unwrap_or_default();

        for (launcher, name) in launchers {
            let games: Vec<_> = statuses
                .iter()
                .filter(|status| status.launcher == *launcher)
                .collect();
            let mut backed_up = 0usize;

            for status in &games {
                dashboard.games += 1;

                match status.state {
                    backup::status::State::Missing => {
                        dashboard.without_backup += 1;
                        dashboard.items.push(DashboardItem {
                            launcher: *launcher,
                            game: status.game.name.clone(),
                            kind: ItemKind::NoBackup,
                            changed: changed_at(&status.game.save_path),
                        });
                    }
                    backup::status::State::Changed => {
                        dashboard.changed += 1;
                        dashboard.items.push(DashboardItem {
                            launcher: *launcher,
                            game: status.game.name.clone(),
                            kind: ItemKind::Changed,
                            changed: changed_at(&status.game.save_path),
                        });
                    }
                    backup::status::State::Good => {}
                }

                if status.state != backup::status::State::Missing {
                    backed_up += 1;
                }
                if let Some(newest) = &status.last_backup {
                    recent.push(RecentBackup {
                        game: status.game.name.clone(),
                        created: newest.created.clone(),
                    });
                }
            }

            dashboard.launchers.push(LauncherSummary {
                name: name.clone(),
                games: games.len(),
                backed_up,
            });
        }

        for (launcher, game) in backup::games_with_backups(config).unwrap_or_default() {
            for entry in backup::list_backups(config, launcher, &game).unwrap_or_default() {
                dashboard.backups += 1;
                dashboard.size += entry.size;
            }
        }

        // The games that need a backup come first, then the ones that changed.
        dashboard.items.sort_by_key(|item| match item.kind {
            ItemKind::NoBackup => 0,
            ItemKind::Changed => 1,
        });

        recent.sort_by(|a, b| b.created.cmp(&a.created));
        recent.truncate(5);
        dashboard.recent = recent;

        dashboard
    }
}

/// When the saves of a game were last changed.
fn changed_at(path: &std::path::Path) -> Option<std::time::SystemTime> {
    path.metadata().and_then(|m| m.modified()).ok()
}
