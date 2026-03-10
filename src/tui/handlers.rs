use crate::backup;
use crate::cli::Launcher;
use crate::tui::app::App;
use crate::tui::state::{Action, PopupMode, Screen};
use anyhow::Result;
use crossterm::event::KeyCode;

impl App {
    pub fn handle_popup_input(&mut self, key: KeyCode) -> Result<bool> {
        if let PopupMode::Confirm { action } = &self.popup_mode {
            let action = *action;
            match key {
                KeyCode::Enter => {
                    self.close_popup();
                    self.execute_action(action)?;
                    return Ok(true);
                }
                KeyCode::Esc => {
                    self.close_popup();
                    return Ok(true);
                }
                _ => return Ok(true),
            }
        }

        match &self.popup_mode {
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
                        if !self.available_backups.is_empty() {
                            self.selected_backup =
                                (self.selected_backup + 1) % self.available_backups.len();
                        }
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        if !self.available_backups.is_empty() {
                            self.selected_backup = if self.selected_backup == 0 {
                                self.available_backups.len() - 1
                            } else {
                                self.selected_backup - 1
                            };
                        }
                    }
                    KeyCode::Enter => {
                        let (backup_id, is_encrypted) =
                            self.available_backups[self.selected_backup].clone();
                        self.pending_backup = Some((backup_id, is_encrypted));
                        if is_encrypted {
                            self.popup_input.clear();
                            self.popup_mode = PopupMode::Decrypt;
                        } else {
                            self.execute_action(Action::RestoreSpecific)?;
                        }
                    }
                    _ => {}
                }
                Ok(true)
            }
            PopupMode::Encrypt | PopupMode::Decrypt => match key {
                KeyCode::Esc => {
                    self.close_popup();
                    self.pending_backup = None;
                    Ok(true)
                }
                KeyCode::Enter => {
                    if let Some(action) = self.current_action {
                        self.execute_action(action)?;
                    }
                    Ok(true)
                }
                KeyCode::Char(c) => {
                    self.popup_input.push(c);
                    Ok(true)
                }
                KeyCode::Backspace => {
                    self.popup_input.pop();
                    Ok(true)
                }
                _ => Ok(true),
            },
            PopupMode::None => Ok(true),
            _ => Ok(true),
        }
    }

    pub fn handle_action_keys(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Char('1') => {
                self.selected_action = 0;
                self.trigger_action(0)?;
            }
            KeyCode::Char('2') => {
                self.selected_action = 1;
                self.trigger_action(1)?;
            }
            KeyCode::Char('3') => {
                self.selected_action = 2;
                self.trigger_action(2)?;
            }
            KeyCode::Char('4') => {
                self.selected_action = 3;
                self.trigger_action(3)?;
            }
            KeyCode::Char('5') => {
                self.selected_action = 4;
                self.trigger_action(4)?;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected_action = (self.selected_action + 1) % 5;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected_action = (self.selected_action + 4) % 5;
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
            KeyCode::Enter => self.select()?,
            _ => {}
        }
        Ok(())
    }

    fn trigger_action(&mut self, action_index: usize) -> Result<()> {
        match action_index {
            0 => self.initiate_action(Action::BackupPlain),
            1 => {
                self.popup_input.clear();
                self.show_popup = true;
                self.popup_mode = PopupMode::Encrypt;
                self.current_action = Some(Action::BackupEncrypted);
            }
            2 => self.initiate_action(Action::RestoreLatest),
            3 => {
                self.popup_input.clear();
                self.show_popup = true;
                self.popup_mode = PopupMode::Decrypt;
                self.current_action = Some(Action::RestoreDecrypt);
            }
            4 => {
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
            _ => {}
        }
        Ok(())
    }

    fn initiate_action(&mut self, action: Action) {
        self.current_action = Some(action);
        match action {
            Action::RestoreLatest | Action::RestoreDecrypt | Action::RestoreSpecific => {
                if self.config.ui.assume {
                    if let Err(e) = self.execute_action(action) {
                        self.show_result(format!("✗ Error: {}", e), true);
                    }
                } else {
                    self.show_popup = true;
                    self.popup_mode = PopupMode::Confirm { action };
                }
            }
            Action::BackupPlain | Action::BackupEncrypted => {
                let _ = self.execute_action(action);
            }
        }
    }

    fn execute_action(&mut self, action: Action) -> Result<()> {
        if self.games.is_empty() {
            self.show_result("No game selected...".to_string(), true);
            return Ok(());
        }

        let launcher = self.launchers[self.selected_launcher].0;
        let game_name = self.games[self.selected_game].name.clone();

        match action {
            Action::BackupPlain => {
                match backup::backup(&self.config, launcher, &game_name, false, false, None) {
                    Ok(path) => {
                        let filename = path
                            .file_name()
                            .map(|n| n.to_string_lossy())
                            .unwrap_or_else(|| "unknown".into());
                        self.show_result(
                            format!(
                                "✓ Backup successful!\n\nSaved: {}\n\nPress Enter to close...",
                                filename
                            ),
                            false,
                        );
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Backup failed:\n{}\n\nPress Enter to close...", e),
                            true,
                        );
                    }
                }
            }
            Action::BackupEncrypted => {
                if self.popup_input.is_empty() {
                    self.show_result(
                        "Password cannot be empty\n\nPress Enter to close...".to_string(),
                        true,
                    );
                    return Ok(());
                }
                match backup::backup(
                    &self.config,
                    launcher,
                    &game_name,
                    true,
                    false,
                    Some(&self.popup_input),
                ) {
                    Ok(path) => {
                        let filename = path
                            .file_name()
                            .map(|n| n.to_string_lossy())
                            .unwrap_or_else(|| "unknown".into());
                        self.show_result(format!("🔒 Encrypted backup successful!\n\nSaved: {}\n\nPress Enter to close...", filename), false);
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Encryption failed:\n{}\n\nPress Enter to close...", e),
                            true,
                        );
                    }
                }
            }
            Action::RestoreLatest => {
                match backup::restore(&self.config, launcher, &game_name, None, false, None) {
                    Ok(_) => {
                        self.show_result("✓ Restore complete!\nYour save has been restored.\n\nPress Enter to close...".to_string(), false);
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Restore failed:\n{}\n\nPress Enter to close...", e),
                            true,
                        );
                    }
                }
            }
            Action::RestoreDecrypt => {
                if self.popup_input.is_empty() {
                    self.show_result(
                        "Password cannot be empty\n\nPress Enter to close...".to_string(),
                        true,
                    );
                    return Ok(());
                }
                match backup::restore(
                    &self.config,
                    launcher,
                    &game_name,
                    None,
                    true,
                    Some(&self.popup_input),
                ) {
                    Ok(_) => {
                        self.show_result("✓ Restore complete!\nYour save has been restored.\n\nPress Enter to close...".to_string(), false);
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Decryption failed:\n{}\n\nPress Enter to close...", e),
                            true,
                        );
                    }
                }
            }
            Action::RestoreSpecific => {
                let (backup_id, needs_decrypt) = match self.pending_backup.take() {
                    Some(b) => b,
                    None => {
                        self.show_result("Error: No backup selected".to_string(), true);
                        return Ok(());
                    }
                };

                if needs_decrypt && self.popup_input.is_empty() {
                    self.show_result(
                        "Password cannot be empty\n\nPress Enter to close".to_string(),
                        true,
                    );
                    return Ok(());
                }

                let password = if needs_decrypt {
                    Some(self.popup_input.as_str())
                } else {
                    None
                };

                match backup::restore(
                    &self.config,
                    launcher,
                    &game_name,
                    Some(&backup_id),
                    needs_decrypt,
                    password,
                ) {
                    Ok(_) => {
                        let msg = if needs_decrypt {
                            format!(
                                "✓ Restored: {}\n(Decrypted and restored)\n\nPress Enter to close...",
                                backup_id
                            )
                        } else {
                            format!("✓ Restored: {}\n\nPress Enter to close", backup_id)
                        };
                        self.show_result(msg, false);
                    }
                    Err(e) => {
                        self.show_result(
                            format!("✗ Restore failed:\n{}\n\nPress Enter to close...", e),
                            true,
                        );
                    }
                }
            }
        }
        Ok(())
    }
}
