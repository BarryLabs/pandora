//! Background work: refreshing the dashboard, and finishing jobs.

use super::{App, Dashboard, Job, JobResult, MessageType, backup, mpsc};

impl App {
    /// Work out the dashboard numbers in the background.
    pub(crate) fn refresh_dashboard(&mut self) {
        let config = self.config.clone();
        let launchers = self.launchers.clone();

        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(JobResult::Dashboard(Dashboard::build(&config, &launchers)));
        });

        self.job = Some(Job {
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

    /// Finish the work that was going on, if it is done.
    pub(crate) fn check_job(&mut self) {
        let Some(job) = self.job.as_mut() else {
            return;
        };

        job.spinner = (job.spinner + 1) % crate::state::SPINNER.len();

        let Ok(result) = job.receiver.try_recv() else {
            return;
        };

        self.job = None;

        match result {
            JobResult::Dashboard(dashboard) => self.dashboard = dashboard,
            JobResult::Done(message) => self.show_result(message, false),
            JobResult::Failed(message) => self.show_result(message, true),
        }
    }
}
