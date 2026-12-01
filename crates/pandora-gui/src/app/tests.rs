use super::*;

fn app() -> App {
    App::build(Config::default())
}

fn row(name: &str) -> Row {
    Row {
        launcher: "retroarch".into(),
        launcher_id: None,
        save_path: None,
        encrypted: false,
        name: name.into(),
        saves: 1,
        size: 10,
        last_backup: None,
        status: Status::Missing,
    }
}

#[test]
fn an_empty_backup_folder_is_refused() {
    assert_eq!(validate_backup_dir(""), Err(BackupDirError::Empty));
    assert_eq!(validate_backup_dir("   "), Err(BackupDirError::Empty));
}

#[test]
fn a_relative_backup_folder_is_refused() {
    assert_eq!(
        validate_backup_dir("backups"),
        Err(BackupDirError::NotAbsolute)
    );
    assert_eq!(
        validate_backup_dir("./backups"),
        Err(BackupDirError::NotAbsolute)
    );
    assert_eq!(
        validate_backup_dir("~/backups"),
        Err(BackupDirError::NotAbsolute)
    );
}

#[test]
fn a_folder_with_a_nul_byte_is_refused() {
    assert_eq!(
        validate_backup_dir("/tmp/bad\0name"),
        Err(BackupDirError::InvalidCharacter)
    );
}

#[test]
fn an_absolute_backup_folder_is_accepted_and_trimmed() {
    let accepted = validate_backup_dir("  /home/me/Backups  ").unwrap();
    assert_eq!(accepted, PathBuf::from("/home/me/Backups"));
}

#[test]
fn a_refused_folder_is_not_saved() {
    // A throwaway config file, so the test never touches the real one.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    std::fs::write(&file, "").unwrap();

    let config = Config {
        source: Some(file.clone()),
        ..Config::default()
    };
    let before = config.paths.backup_dir.clone();

    let mut app = App::build(config);
    app.settings.backup_dir = "relative/path".into();
    app.use_backup_dir();

    assert_eq!(
        app.config.paths.backup_dir, before,
        "the setting is unchanged"
    );
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "",
        "nothing was written to the settings file"
    );
    assert!(app.message.as_deref().unwrap().contains("full path"));
}

#[test]
fn the_search_narrows_the_games() {
    let mut app = app();
    app.rows = vec![row("Hollow Knight"), row("Celeste"), row("Hades")];
    app.search = "HA".into();
    assert_eq!(app.filter(), vec![2]);

    app.search.clear();
    assert_eq!(app.filter(), vec![0, 1, 2]);
}

#[test]
fn backing_up_with_no_game_picked_says_so() {
    let mut app = app();
    app.rows = vec![row("Celeste")];
    app.search = "zzz".into();
    app.filtered = app.filter();

    app.backup_selected();

    assert!(app.job.is_none());
    assert_eq!(app.message.as_deref(), Some(NO_GAME_PICKED));
}

#[test]
fn a_second_job_is_not_started_while_one_runs() {
    let mut app = app();
    let (_tx, rx) = mpsc::channel();
    app.job = Some(Job {
        label: "busy".into(),
        receiver: rx,
    });
    app.rows = vec![row("Celeste")];
    app.filtered = app.filter();

    app.backup_selected();

    assert_eq!(app.job.as_ref().unwrap().label, "busy");
    assert_eq!(
        app.message.as_deref(),
        Some("Wait for the current work to finish.")
    );
}

#[test]
fn an_encrypted_action_asks_for_the_password_first() {
    let mut app = app();
    app.config.backup.default_encrypt = true;
    app.rows = vec![row("Celeste")];
    app.filtered = app.filter();

    app.backup_selected();

    assert_eq!(app.action, Some(PendingAction::Backup));
    assert!(
        app.job.is_none(),
        "nothing runs before the password is given"
    );
}

#[test]
fn an_empty_password_is_not_used() {
    let mut app = app();
    app.action = Some(PendingAction::Restore);
    app.password = Zeroizing::new(String::new());

    app.confirm_action();

    assert!(app.job.is_none());
    assert_eq!(
        app.message.as_deref(),
        Some("A password is required for this action.")
    );
}

#[test]
fn cancelling_wipes_the_password_and_closes_the_prompt() {
    let mut app = app();
    app.action = Some(PendingAction::Backup);
    app.password = Zeroizing::new("hunter2".into());

    app.cancel_action();

    assert!(app.action.is_none());
    assert!(app.password.is_empty());
}

#[test]
fn a_finished_action_reports_its_message() {
    let mut app = app();
    let (tx, rx) = mpsc::channel();
    app.job = Some(Job {
        label: "Backing up...".into(),
        receiver: rx,
    });
    tx.send(JobResult::Failed("Backup failed: disk full".into()))
        .unwrap();

    app.check_job();

    assert!(app.job.is_none());
    assert_eq!(app.message.as_deref(), Some("Backup failed: disk full"));
}

#[test]
fn a_job_that_vanishes_is_reported_not_silent() {
    let mut app = app();
    let (tx, rx) = mpsc::channel::<JobResult>();
    app.job = Some(Job {
        label: "Restoring...".into(),
        receiver: rx,
    });
    drop(tx);

    app.check_job();

    assert!(app.job.is_none());
    assert!(
        app.message
            .as_deref()
            .unwrap()
            .contains("stopped unexpectedly")
    );
}

#[test]
fn the_settings_button_opens_and_closes_the_window() {
    let mut app = app();
    assert!(!app.settings.open, "the window starts closed");

    app.toggle_settings();
    assert!(app.settings.open, "the first press opens it");

    app.toggle_settings();
    assert!(!app.settings.open, "the same press closes it again");
}

#[test]
fn opening_the_settings_again_keeps_the_backup_folder_typed() {
    let mut app = app();
    app.config.paths.backup_dir = Some(PathBuf::from("/tmp/backups"));

    app.toggle_settings();
    assert_eq!(app.settings.backup_dir, "/tmp/backups");

    app.settings.backup_dir = "/tmp/typed-but-not-used".into();
    app.toggle_settings();
    assert!(!app.settings.open);

    app.toggle_settings();
    assert_eq!(
        app.settings.backup_dir, "/tmp/typed-but-not-used",
        "what was typed is still there"
    );
}
