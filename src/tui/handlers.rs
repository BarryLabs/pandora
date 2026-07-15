use crate::backup;
use crate::tui::app::App;
use crate::tui::state::{Action, PopupMode};
use anyhow::Result;
use crossterm::event::KeyCode;

impl App {
    pub fn handle_popup_input(&mut self, key: KeyCode) -> Result<bool> {
        match &self.popup_mode {
            PopupMode::Confirm { action } => {
                let action = *action;
                match key {
                    KeyCode::Enter => {
                        self.close_popup();
                        self.execute_action(action)?;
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
                    self.popup_input.clear();
                    self.popup_mode = PopupMode::Encrypt;
                    Ok(true)
                }
                KeyCode::Enter | KeyCode::Char('n') => {
                    self.close_popup();
                    self.execute_action(Action::Backup)?;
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
                    KeyCode::Down | KeyCode::Char('j') if !self.available_backups.is_empty() => {
                        self.selected_backup =
                            (self.selected_backup + 1) % self.available_backups.len();
                    }
                    KeyCode::Up | KeyCode::Char('k') if !self.available_backups.is_empty() => {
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
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected_action = (self.selected_action + 1) % 3;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected_action = (self.selected_action + 2) % 3;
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
            0 => {
                self.show_popup = true;
                self.popup_mode = PopupMode::ConfirmEncrypt;
                self.current_action = Some(Action::Backup);
            }
            1 => {
                self.load_available_backups()?;
                if self.available_backups.is_empty() {
                    self.show_result("No backups found...".to_string(), true);
                } else {
                    let entry = &self.available_backups[0];
                    if entry.encrypted {
                        self.popup_input.clear();
                        self.popup_mode = PopupMode::Decrypt;
                        self.current_action = Some(Action::RestoreLatest);
                    } else if self.config.ui.assume {
                        self.execute_action(Action::RestoreLatest)?;
                    } else {
                        self.show_popup = true;
                        self.popup_mode = PopupMode::Confirm {
                            action: Action::RestoreLatest,
                        };
                    }
                }
            }
            2 => {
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

    fn execute_action(&mut self, action: Action) -> Result<()> {
        let Some(game) = self.selected_game() else {
            self.show_result("No game selected...".to_string(), true);
            return Ok(());
        };

        let Some(launcher) = self.selected_launcher() else {
            self.show_result("No launcher selected...".to_string(), true);
            return Ok(());
        };

        let game_name = game.name.clone();

        match action {
            Action::Backup => {
                let (encrypt, password) = if self.popup_mode == PopupMode::Encrypt {
                    if self.popup_input.is_empty() {
                        self.show_result("Password cannot be empty...".to_string(), true);
                        return Ok(());
                    }
                    (true, Some(self.popup_input.as_str()))
                } else {
                    (false, None)
                };

                match backup::backup(
                    &self.config,
                    launcher,
                    &game_name,
                    None,
                    encrypt,
                    false,
                    password,
                ) {
                    Ok(path) => {
                        let icon = if encrypt { "🔒" } else { "💾" };
                        let filename = path
                            .file_name()
                            .map(|n| n.to_string_lossy())
                            .unwrap_or_default();
                        self.show_result(
                            format!(
                                "{} Backup successful!\n\nSaved: {}\n\nPress Enter",
                                icon, filename
                            ),
                            false,
                        );
                    }
                    Err(e) => {
                        self.show_result(format!("✗ Backup failed:\n{}\n\nPress Enter", e), true)
                    }
                }
            }
            Action::RestoreLatest => {
                let (backup_id, needs_decrypt) = self
                    .available_backups
                    .first()
                    .map(|entry| (entry.id.clone(), entry.encrypted))
                    .unwrap_or_default();

                let password = if needs_decrypt {
                    if self.popup_input.is_empty() {
                        self.show_result(
                            "Password required for encrypted backup...".to_string(),
                            true,
                        );
                        return Ok(());
                    }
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
                    Ok(_) => self.show_result(
                        "✓ Restore complete!\n\nPress Enter to close".to_string(),
                        false,
                    ),
                    Err(e) => {
                        self.show_result(format!("✗ Restore failed:\n{}\n\nPress Enter", e), true)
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

                let password = if needs_decrypt {
                    if self.popup_input.is_empty() {
                        self.show_result("Password cannot be empty".to_string(), true);
                        return Ok(());
                    }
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
                            format!("✓ Restored: {}\n(Decrypted)\n\nPress Enter", backup_id)
                        } else {
                            format!("✓ Restored: {}\n\nPress Enter", backup_id)
                        };
                        self.show_result(msg, false);
                    }
                    Err(e) => {
                        self.show_result(format!("✗ Restore failed:\n{}\n\nPress Enter", e), true)
                    }
                }
            }
        }
        Ok(())
    }
}
