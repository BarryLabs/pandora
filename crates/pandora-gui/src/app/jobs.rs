//! Background work: looking for saves, checking and backing up, and taking results back.

use super::scan::scan;
use super::{App, Job, JobResult, PendingAction, Status, TryRecvError, Zeroizing, mpsc};

impl App {
    /// Whether a job is running.
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    /// Check every backup against its checksum, on another thread.
    pub fn verify_all(&mut self) {
        if self.is_busy() {
            self.message = Some("Wait for the current work to finish.".into());
            return;
        }

        let config = self.config.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = match pandora_core::backup::verify_backups(&config, None, None) {
                Ok(checks) => {
                    use pandora_core::backup::integrity::ChecksumStatus;
                    let good = checks
                        .iter()
                        .filter(|c| c.status == ChecksumStatus::Valid)
                        .count();
                    let broken = checks
                        .iter()
                        .filter(|c| {
                            matches!(c.status, ChecksumStatus::Mismatch | ChecksumStatus::Broken)
                        })
                        .count();
                    let unchecked = checks
                        .iter()
                        .filter(|c| c.status == ChecksumStatus::Missing)
                        .count();
                    if broken == 0 {
                        JobResult::Action(format!(
                            "{good} backups are good. {unchecked} have no checksum to check."
                        ))
                    } else {
                        JobResult::Failed(format!(
                            "{broken} of {} backups failed their checksum.",
                            checks.len()
                        ))
                    }
                }
                Err(error) => JobResult::Failed(format!("Verify failed: {error}")),
            };
            let _ = tx.send(result);
        });

        self.job = Some(Job {
            label: "Checking backups...".into(),
            receiver: rx,
        });
        self.message = None;
    }

    /// Back up every game that has no backup yet or has changed, on another
    /// thread. Like the command line, one game failing does not stop the rest.
    pub fn back_up_all(&mut self) {
        if self.is_busy() {
            self.message = Some("Wait for the current work to finish.".into());
            return;
        }

        // The scan already found these games and their save paths, so each one
        // is backed up as it was found. Looking every game up again would
        // search the whole disk once per game.
        let targets: Vec<(pandora_core::cli::Launcher, pandora_core::Game)> = self
            .rows
            .iter()
            .filter(|row| row.status != Status::Good)
            .filter_map(|row| row.launcher_id.zip(row.game.clone()))
            .collect();

        if targets.is_empty() {
            self.message = Some("Everything is already backed up.".into());
            return;
        }

        if self.config.backup.default_encrypt {
            self.ask_for_password(PendingAction::BackupAll);
            return;
        }

        self.run_backup_all(targets, None);
    }

    /// Run the batch backup, with a password if encryption is on.
    pub(super) fn run_backup_all(
        &mut self,
        targets: Vec<(pandora_core::cli::Launcher, pandora_core::Game)>,
        password: Option<Zeroizing<String>>,
    ) {
        let config = self.config.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let encrypt = config.backup.default_encrypt;
            let keep_plaintext = config.backup.keep_plaintext;
            let pass = password.as_deref().map(String::as_str);
            let total = targets.len();
            let mut done = 0usize;
            let mut failed = 0usize;
            for (launcher, game) in &targets {
                match pandora_core::backup::backup_entry(
                    &config,
                    *launcher,
                    game,
                    None,
                    encrypt,
                    keep_plaintext,
                    pass,
                ) {
                    Ok(_) => done += 1,
                    Err(_) => failed += 1,
                }
            }
            let result = if failed == 0 {
                JobResult::Action(format!("Backed up {done} games."))
            } else {
                JobResult::Failed(format!(
                    "Backed up {done} of {total} games. {failed} could not be backed up."
                ))
            };
            let _ = tx.send(result);
        });

        self.job = Some(Job {
            label: "Backing up everything...".into(),
            receiver: rx,
        });
        self.message = None;
    }

    /// Look for saves again, for instance after settings have changed.
    pub fn refresh(&mut self) {
        self.start_scan();
    }

    /// Look for saves on another thread.
    ///
    /// The interface stays awake while it happens, and goes back to sleep when
    /// it is done.
    pub fn start_scan(&mut self) {
        if self.is_busy() {
            return;
        }

        let config = self.config.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = scan(&config).map_or_else(
                |error| JobResult::Failed(format!("Could not look for saves: {error}")),
                JobResult::Scan,
            );
            let _ = tx.send(result);
        });

        self.job = Some(Job {
            label: "Looking for saves...".to_string(),
            receiver: rx,
        });
    }

    /// Take the result of the work, if it is ready.
    pub fn check_job(&mut self) {
        let Some(job) = &self.job else {
            return;
        };

        let result = match job.receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.job = None;
                self.message = Some("The work stopped unexpectedly. Nothing was changed.".into());
                return;
            }
        };
        self.job = None;

        match result {
            JobResult::Scan((summary, rows)) => {
                self.summary = summary;
                self.rows = rows;
                self.filtered = self.filter();
                self.selected = 0;
            }
            JobResult::Action(message) => {
                self.message = Some(message);
                self.start_scan();
            }
            JobResult::Failed(message) => self.message = Some(message),
        }
    }
}
