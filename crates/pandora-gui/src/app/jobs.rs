//! Background work: looking for saves, checking and backing up, and taking results back.

use super::scan::scan;
use super::{App, Job, JobResult, Status, TryRecvError, mpsc};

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
                        .filter(|c| c.status == ChecksumStatus::Mismatch)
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

        let targets: Vec<(pandora_core::cli::Launcher, String)> = self
            .rows
            .iter()
            .filter(|row| row.status != Status::Good)
            .filter_map(|row| row.launcher_id.map(|id| (id, row.name.clone())))
            .collect();

        if targets.is_empty() {
            self.message = Some("Everything is already backed up.".into());
            return;
        }

        let config = self.config.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let encrypt = config.backup.default_encrypt;
            let keep_plaintext = config.backup.keep_plaintext;
            let total = targets.len();
            let mut done = 0usize;
            let mut failed = 0usize;
            for (launcher, game) in &targets {
                match pandora_core::backup::backup(
                    &config,
                    *launcher,
                    game,
                    None,
                    encrypt,
                    keep_plaintext,
                    None,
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
            // The window may have closed; nothing is lost if nobody is listening.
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
