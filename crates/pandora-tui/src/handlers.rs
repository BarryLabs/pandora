use crate::app::{App, Job, JobResult, Trashed};
use crate::state::{Action, MessageType, PopupMode};
use anyhow::Result;
use crossterm::event::KeyCode;
use pandora_core::backup;
use pandora_core::cli::Launcher;
use pandora_core::config::Config;
use std::fmt::Write as _;
use zeroize::Zeroizing;

impl App {
    pub fn handle_popup_input(&mut self, key: KeyCode) -> Result<bool> {
        match &self.popup_mode {
            PopupMode::Confirm { action } => {
                let action = *action;
                match key {
                    KeyCode::Enter => {
                        self.close_popup();
                        self.execute_action(action, None);
                        Ok(true)
                    }
                    KeyCode::Esc => {
                        self.close_popup();
                        Ok(true)
                    }
                    _ => Ok(true),
                }
            }
            PopupMode::ConfirmEncrypt => match key {
                KeyCode::Char('y') => {
                    self.popup_input = Zeroizing::new(String::new());
                    self.popup_mode = PopupMode::Encrypt;
                    Ok(true)
                }
                KeyCode::Enter | KeyCode::Char('n') => {
                    self.close_popup();
                    self.execute_action(Action::Backup, None);
                    Ok(true)
                }
                KeyCode::Esc => {
                    self.close_popup();
                    Ok(true)
                }
                _ => Ok(true),
            },
            PopupMode::Result { .. } => {
                if key == KeyCode::Enter || key == KeyCode::Esc {
                    self.close_popup();
                }
                Ok(true)
            }
            PopupMode::SelectBackup => {
                if self.available_backups.is_empty() {
                    self.close_popup();
                    return Ok(true);
                }
                match key {
                    KeyCode::Esc => self.close_popup(),
                    KeyCode::Down | KeyCode::Char('j') => {
                        self.selected_backup =
                            (self.selected_backup + 1) % self.available_backups.len();
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        self.selected_backup = if self.selected_backup == 0 {
                            self.available_backups.len() - 1
                        } else {
                            self.selected_backup - 1
                        };
                    }
                    KeyCode::Enter => {
                        let entry = self.available_backups[self.selected_backup].clone();
                        self.pending_backup = Some((entry.id, entry.encrypted));
                        if entry.encrypted {
                            self.popup_input = Zeroizing::new(String::new());
                            self.popup_mode = PopupMode::Decrypt;
                            self.current_action = Some(Action::RestoreSpecific);
                        } else {
                            self.execute_action(Action::RestoreSpecific, None);
                        }
                    }
                    KeyCode::Char('d') => {
                        let entry = self.available_backups[self.selected_backup].clone();
                        self.close_popup();
                        self.delete_backup(&entry.id);
                    }
                    _ => {}
                }
                Ok(true)
            }
            PopupMode::Encrypt | PopupMode::Decrypt => {
                self.handle_password_popup(key);
                Ok(true)
            }
            PopupMode::None => Ok(true),
        }
    }

    /// Type into the password prompt, then wipe it as soon as it is submitted.
    fn handle_password_popup(&mut self, key: KeyCode) {
        match key {
            KeyCode::Esc => {
                self.close_popup();
            }
            KeyCode::Enter => {
                let password = Zeroizing::new(std::mem::take(&mut *self.popup_input));
                let batch = self.pending_backup_all;
                let action = self.current_action;
                self.close_popup();
                if batch {
                    self.run_backup_all(Some(password));
                } else if let Some(action) = action {
                    self.execute_action(action, Some(password));
                }
            }
            KeyCode::Char(c) if !c.is_control() => {
                self.popup_input.push(c);
            }
            KeyCode::Backspace => {
                self.popup_input.pop();
            }
            _ => {}
        }
    }

    pub fn handle_action_keys(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Char(c) if c.is_ascii_digit() && c != '0' => {
                let index = c.to_digit(10).unwrap_or(1) as usize - 1;
                if index < Action::ALL.len() {
                    self.selected_action = index;
                    self.trigger_action(index)?;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected_action = (self.selected_action + 1) % Action::ALL.len();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected_action =
                    (self.selected_action + Action::ALL.len() - 1) % Action::ALL.len();
            }
            KeyCode::Enter => self.trigger_action(self.selected_action)?,
            KeyCode::Char('b') | KeyCode::Backspace => self.go_back(),
            _ => {}
        }
        Ok(())
    }

    pub fn handle_navigation(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Down | KeyCode::Char('j') => self.next(),
            KeyCode::Up | KeyCode::Char('k') => self.previous(),
            KeyCode::Enter => self.select(),
            KeyCode::Char('b') if self.screen == crate::state::Screen::Launchers => {
                self.backup_all_for_launcher();
            }
            _ => {}
        }
        Ok(())
    }

    /// Back up every game of the selected launcher, the same as
    /// `pandora backup <launcher> --all`.
    ///
    /// Runs in the background and reports how many games were backed up, which
    /// ones failed and why. When default encryption is enabled, the password is
    /// asked for here before any work starts.
    pub(crate) fn backup_all_for_launcher(&mut self) {
        if self.selected_launcher().is_none() {
            return;
        }
        if self.job.is_some() {
            self.show_result("Something else is already running.".to_string(), true);
            return;
        }

        if self.config.backup.default_encrypt {
            self.pending_backup_all = true;
            self.popup_input = Zeroizing::new(String::new());
            self.show_popup = true;
            self.popup_mode = PopupMode::Encrypt;
            return;
        }

        self.run_backup_all(None);
    }

    fn run_backup_all(&mut self, password: Option<Zeroizing<String>>) {
        let Some(launcher) = self.selected_launcher() else {
            return;
        };
        let config = self.config.clone();
        let label = format!("Backing up every {launcher} game...");
        let (tx, rx) = std::sync::mpsc::channel();

        std::thread::spawn(move || {
            let _ = tx.send(backup_all(
                &config,
                launcher,
                password.as_deref().map(String::as_str),
            ));
        });

        self.job = Some(Job {
            label,
            receiver: rx,
            spinner: 0,
        });
    }

    fn trigger_action(&mut self, action_index: usize) -> Result<()> {
        let Some(action) = Action::ALL.get(action_index).copied() else {
            return Ok(());
        };

        match action {
            Action::Backup => {
                self.current_action = Some(Action::Backup);
                self.popup_input = Zeroizing::new(String::new());
                self.show_popup = true;
                if self.config.backup.default_encrypt {
                    self.popup_mode = PopupMode::Encrypt;
                } else {
                    self.popup_mode = PopupMode::ConfirmEncrypt;
                }
            }
            Action::RestoreLatest => {
                self.load_available_backups()?;
                if self.available_backups.is_empty() {
                    self.show_result("No backups found...".to_string(), true);
                } else {
                    let entry = self.available_backups[0].clone();
                    if entry.encrypted {
                        self.popup_input = Zeroizing::new(String::new());
                        self.show_popup = true;
                        self.popup_mode = PopupMode::Decrypt;
                        self.current_action = Some(Action::RestoreLatest);
                    } else if self.config.ui.assume {
                        self.execute_action(Action::RestoreLatest, None);
                    } else {
                        self.show_popup = true;
                        self.popup_mode = PopupMode::Confirm {
                            action: Action::RestoreLatest,
                        };
                    }
                }
            }
            Action::RestoreSpecific => {
                self.load_available_backups()?;
                if self.available_backups.is_empty() {
                    self.show_result("No backups found...".to_string(), true);
                } else {
                    self.selected_backup = 0;
                    self.show_popup = true;
                    self.popup_mode = PopupMode::SelectBackup;
                    self.current_action = Some(Action::RestoreSpecific);
                }
            }
            Action::Verify => {
                self.verify_backups();
            }
        }
        Ok(())
    }

    fn execute_action(&mut self, action: Action, password: Option<Zeroizing<String>>) {
        let Some(game) = self.selected_game().cloned() else {
            self.show_result("No game selected...".to_string(), true);
            return;
        };

        let Some(launcher) = self.selected_launcher() else {
            self.show_result("No launcher selected...".to_string(), true);
            return;
        };

        let game_name = game.name.clone();

        match action {
            Action::Backup => self.run_backup(launcher, &game, password),
            Action::RestoreLatest => self.run_restore(launcher, &game_name, None, password),
            Action::RestoreSpecific => self.run_restore(launcher, &game_name, Some(()), password),
            Action::Verify => self.verify_backups(),
        }
    }

    /// Create a backup of the selected game.
    ///
    /// The work happens in the background, so the interface stays alive and
    /// shows what it is doing.
    fn run_backup(
        &mut self,
        launcher: Launcher,
        game: &pandora_core::Game,
        password: Option<Zeroizing<String>>,
    ) {
        let encrypt = password.is_some();
        if encrypt && password.as_ref().is_none_or(|p| p.is_empty()) {
            self.show_result("Password cannot be empty...".to_string(), true);
            return;
        }

        let keep_plaintext = encrypt && self.config.backup.keep_plaintext;

        let config = self.config.clone();
        let game = game.clone();
        let label = format!("Backing up {}...", game.name);

        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = backup::backup_entry(
                &config,
                launcher,
                &game,
                None,
                encrypt,
                keep_plaintext,
                password.as_deref().map(String::as_str),
            );

            let message = match result {
                Ok(path) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    JobResult::Done(format!("💾 Backup successful!\n\nSaved: {name}"))
                }
                Err(e) => JobResult::Failed(format!("✗ Backup failed:\n{e:#}")),
            };

            let _ = tx.send(message);
        });

        self.job = Some(Job {
            label,
            receiver: rx,
            spinner: 0,
        });
    }

    /// Restore the selected game.
    ///
    /// `pending` is `Some` when a backup was picked from the list, and `None`
    /// restores the most recent one.
    fn run_restore(
        &mut self,
        launcher: Launcher,
        game_name: &str,
        pending: Option<()>,
        password: Option<Zeroizing<String>>,
    ) {
        let (backup_id, needs_decrypt) = match pending {
            Some(()) => {
                let Some(entry) = self.pending_backup.take() else {
                    self.show_result("Error: No backup selected".to_string(), true);
                    return;
                };
                entry
            }
            None => self
                .available_backups
                .first()
                .map(|entry| (entry.id.clone(), entry.encrypted))
                .unwrap_or_default(),
        };

        if needs_decrypt && password.as_ref().is_none_or(|p| p.is_empty()) {
            self.show_result(
                "Password required for encrypted backup...".to_string(),
                true,
            );
            return;
        }

        let config = self.config.clone();
        let game_name = game_name.to_string();
        let label = format!("Restoring {game_name}...");

        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = backup::restore_with_report(
                &config,
                launcher,
                &game_name,
                Some(&backup_id),
                needs_decrypt,
                password.as_deref().map(String::as_str),
            );

            let message = match result {
                Ok(report) => {
                    let decrypted = if needs_decrypt { "\n(Decrypted)" } else { "" };
                    let unverified = report
                        .unverified_warning()
                        .map(|w| format!("\n⚠ Unverified: {w}"))
                        .unwrap_or_default();
                    JobResult::Done(format!(
                        "✓ Restored: {backup_id}{decrypted}{unverified}\n\nPress Enter"
                    ))
                }
                Err(e) => JobResult::Failed(format!("✗ Restore failed:\n{e:#}\n\nPress Enter")),
            };

            let _ = tx.send(message);
        });

        self.job = Some(Job {
            label,
            receiver: rx,
            spinner: 0,
        });
    }

    /// Check that the backups of the selected game are still good.
    fn verify_backups(&mut self) {
        let Some(game) = self.selected_game().cloned() else {
            return;
        };
        let Some(launcher) = self.selected_launcher() else {
            return;
        };

        let config = self.config.clone();
        let game_name = game.name;
        let label = format!("Checking the backups of {game_name}...");

        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let checks = backup::verify_backups(&config, Some(launcher), Some(&game_name));

            let message = match checks {
                Ok(checks) => {
                    let broken = checks
                        .iter()
                        .filter(|c| {
                            matches!(
                                c.status,
                                pandora_core::backup::integrity::ChecksumStatus::Mismatch
                                    | pandora_core::backup::integrity::ChecksumStatus::Broken
                            )
                        })
                        .count();
                    let unchecked = checks
                        .iter()
                        .filter(|c| {
                            c.status == pandora_core::backup::integrity::ChecksumStatus::Missing
                        })
                        .count();

                    if broken == 0 {
                        JobResult::Done(format!(
                            "✓ {} backups are all good.\n{unchecked} have no checksum to check.",
                            checks.len()
                        ))
                    } else {
                        JobResult::Failed(format!(
                            "✗ {broken} of {} backups are broken.\n\nPress Enter",
                            checks.len()
                        ))
                    }
                }
                Err(e) => JobResult::Failed(format!("✗ Could not check the backups:\n{e:#}")),
            };

            let _ = tx.send(message);
        });

        self.job = Some(Job {
            label,
            receiver: rx,
            spinner: 0,
        });
    }

    /// Move a backup to the trash, so it can be put back.
    fn delete_backup(&mut self, backup_id: &str) {
        let Some(game) = self.selected_game().cloned() else {
            return;
        };
        let Some(launcher) = self.selected_launcher() else {
            return;
        };

        match backup::trash_backup(&self.config, launcher, &game.name, backup_id) {
            Ok(path) => {
                let file = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.trashed = Some(Trashed {
                    launcher,
                    game: game.name.clone(),
                    file,
                });
                self.set_message(
                    format!("Moved {backup_id} to the trash. Press 'u' to put it back."),
                    MessageType::Info,
                );
                self.load_available_backups().ok();
            }
            Err(e) => self.show_result(format!("✗ Could not delete it:\n{e:#}"), true),
        }
    }
}

/// Back up every game of one launcher, one at a time.
///
/// A game that fails does not stop the rest; every failure is reported with
/// the reason it failed.
pub(crate) fn backup_all(config: &Config, launcher: Launcher, password: Option<&str>) -> JobResult {
    let games = match launcher.find_games(Some(config)) {
        Ok(games) => games,
        Err(e) => return JobResult::Failed(format!("✗ Could not look for games:\n{e:#}")),
    };
    if games.is_empty() {
        return JobResult::Failed(format!("No games found for {launcher}."));
    }

    let encrypt = password.is_some();
    let keep_plaintext = encrypt && config.backup.keep_plaintext;
    let mut done = 0usize;
    let mut failed: Vec<(String, String)> = Vec::new();
    for game in &games {
        match backup::backup_entry(
            config,
            launcher,
            game,
            None,
            encrypt,
            keep_plaintext,
            password,
        ) {
            Ok(_) => done += 1,
            Err(e) => failed.push((game.name.clone(), format!("{e:#}"))),
        }
    }

    if failed.is_empty() {
        return JobResult::Done(format!(
            "💾 Backed up {done} {launcher} games.\n\nEvery save is safe."
        ));
    }

    let mut report = format!("Backed up {done} games, but {} failed:\n", failed.len());
    for (name, reason) in &failed {
        let _ = writeln!(report, "\n{name}:\n  {reason}");
    }
    JobResult::Failed(report)
}
