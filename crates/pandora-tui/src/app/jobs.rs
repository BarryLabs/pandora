//! Background work: refreshing the dashboard, and finishing jobs.

use super::{App, Dashboard, Job, JobResult, MessageType, backup, mpsc};

impl App {
    /// Work out the dashboard numbers in the background.
    ///
    /// A refresh never replaces a job that is already running, so backing up
    /// or restoring a game is never interrupted by `r`.
    pub(crate) fn refresh_dashboard(&mut self) {
        let config = self.config.clone();
        let launchers = self.launchers.clone();

        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(JobResult::Dashboard(Dashboard::build(&config, &launchers)));
        });

        self.dashboard_job = Some(Job {
            label: "Looking at your saves...".to_string(),
            receiver: rx,
            spinner: 0,
        });
    }

    /// Put the last deleted backup back.
    pub(crate) fn undo_delete(&mut self) {
        let Some(trashed) = self.trashed.take() else {
            return;
        };

        match backup::untrash_backup(&self.config, trashed.launcher, &trashed.game, &trashed.file) {
            Ok(path) => {
                self.set_message(format!("Put {} back.", path.display()), MessageType::Info);
                self.load_available_backups().ok();
            }
            Err(e) => self.set_message(format!("Could not undo that: {e:#}"), MessageType::Error),
        }
    }

    /// Finish the work that is going on, if it is done.
    ///
    /// Returns whether a job finished, so the event loop can draw its result.
    pub(crate) fn check_job(&mut self) -> bool {
        let mut changed = false;

        if let Some(job) = self.job.as_mut() {
            job.spinner = (job.spinner + 1) % crate::state::SPINNER.len();
            if let Ok(result) = job.receiver.try_recv() {
                self.job = None;
                match result {
                    JobResult::Dashboard(dashboard) => self.dashboard = dashboard,
                    JobResult::Done(message) => self.show_result(message, false),
                    JobResult::Failed(message) => self.show_result(message, true),
                }
                changed = true;
            }
        }

        if let Some(job) = self.dashboard_job.as_mut() {
            job.spinner = (job.spinner + 1) % crate::state::SPINNER.len();
            if let Ok(result) = job.receiver.try_recv() {
                self.dashboard_job = None;
                if let JobResult::Dashboard(dashboard) = result {
                    self.dashboard = dashboard;
                    changed = true;
                }
            }
        }

        changed
    }
}
