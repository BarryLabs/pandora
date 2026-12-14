//! Backing up and restoring the picked game, and the password prompt that guards them.

use super::state::NO_GAME_PICKED;
use super::{App, Job, JobResult, Path, PendingAction, Row, Zeroizing, mpsc};

impl App {
    /// Back up the selected game.
    pub fn backup_selected(&mut self) {
        if self.is_busy() {
            self.message = Some("Wait for the current work to finish.".into());
            return;
        }
        if self.config.backup.default_encrypt {
            self.ask_for_password(PendingAction::Backup);
            return;
        }
        self.run_backup(None);
    }

    /// Restore the newest backup of the selected game.
    pub fn restore_selected(&mut self) {
        if self.is_busy() {
            self.message = Some("Wait for the current work to finish.".into());
            return;
        }
        if self.selected_row().is_some_and(|row| row.encrypted) {
            self.ask_for_password(PendingAction::Restore);
            return;
        }
        self.run_restore(None);
    }

    /// Open the password prompt, with an empty password.
    pub(super) fn ask_for_password(&mut self, action: PendingAction) {
        self.action = Some(action);
        self.password = Zeroizing::new(String::new());
        self.focus_password = true;
    }

    /// Close the password prompt and wipe what was typed.
    pub fn cancel_action(&mut self) {
        self.action = None;
        self.password = Zeroizing::new(String::new());
        self.focus_password = false;
    }

    /// Confirm the pending password-gated action.
    pub fn confirm_action(&mut self) {
        let Some(action) = self.action else {
            return;
        };
        if self.password.is_empty() {
            self.message = Some("A password is required for this action.".into());
            return;
        }

        let password = std::mem::take(&mut self.password);
        self.action = None;

        match action {
            PendingAction::Backup => self.run_backup(Some(password)),
            PendingAction::BackupAll => {
                let targets = self
                    .rows
                    .iter()
                    .filter(|row| row.status != super::Status::Good)
                    .filter_map(|row| row.launcher_id.zip(row.game.clone()))
                    .collect();
                self.run_backup_all(targets, Some(password));
            }
            PendingAction::Restore => self.run_restore(Some(password)),
        }
    }

    fn run_backup(&mut self, password: Option<Zeroizing<String>>) {
        let Some(row) = self.selected_row().cloned() else {
            self.message = Some(NO_GAME_PICKED.into());
            return;
        };
        let Some(launcher) = row.launcher_id else {
            self.message =
                Some("This game was not found on this computer, so it cannot be backed up.".into());
            return;
        };
        let config = self.config.clone();
        let name = row.name;
        let found = row.game;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let encrypt = config.backup.default_encrypt;
            let keep_plaintext = config.backup.keep_plaintext;
            let pass = password.as_deref().map(String::as_str);

            // A game the scan found is backed up as it was found. Only a game
            // with no save path of its own has to be looked for again.
            let result = found.as_ref().map_or_else(
                || {
                    pandora_core::backup::backup(
                        &config,
                        launcher,
                        &name,
                        None,
                        encrypt,
                        keep_plaintext,
                        pass,
                    )
                },
                |game| {
                    pandora_core::backup::backup_entry(
                        &config,
                        launcher,
                        game,
                        None,
                        encrypt,
                        keep_plaintext,
                        pass,
                    )
                },
            );

            let _ = tx.send(match result {
                Ok(_) => JobResult::Action(format!("Backed up {name}.")),
                Err(error) => JobResult::Failed(format!("Backup failed: {error}")),
            });
        });
        self.job = Some(Job {
            label: "Backing up...".into(),
            receiver: rx,
        });
        self.message = None;
    }

    fn run_restore(&mut self, password: Option<Zeroizing<String>>) {
        let Some(row) = self.selected_row().cloned() else {
            self.message = Some(NO_GAME_PICKED.into());
            return;
        };
        let Some(launcher) = row.launcher_id else {
            self.message =
                Some("This game was not found on this computer, so it cannot be restored.".into());
            return;
        };
        let config = self.config.clone();
        let game = row.name;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let decrypt = password.is_some();
            let result = pandora_core::backup::restore_with_report(
                &config,
                launcher,
                &game,
                None,
                decrypt,
                password.as_deref().map(String::as_str),
            );
            let _ = tx.send(match result {
                Ok(report) => JobResult::Action(report.unverified_warning().map_or_else(
                    || format!("Restored {game}."),
                    |warning| format!("Restored {game}, unverified. {warning}"),
                )),
                Err(error) => JobResult::Failed(format!("Restore failed: {error}")),
            });
        });
        self.job = Some(Job {
            label: "Restoring...".into(),
            receiver: rx,
        });
        self.message = None;
    }

    fn selected_row(&self) -> Option<&Row> {
        self.filtered
            .get(self.selected)
            .and_then(|index| self.rows.get(*index))
    }

    /// The games that match the search.
    #[must_use]
    pub fn filter(&self) -> Vec<usize> {
        let search = self.search.to_lowercase();

        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| search.is_empty() || row.name.to_lowercase().contains(&search))
            .map(|(index, _)| index)
            .collect()
    }

    /// The folder the backups go in, if one is set.
    #[must_use]
    pub fn backup_dir(&self) -> Option<&Path> {
        self.config.paths.backup_dir.as_deref()
    }
}
