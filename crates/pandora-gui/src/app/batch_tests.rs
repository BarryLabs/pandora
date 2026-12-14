//! Tests for backing up and checking everything at once.

use super::*;

#[test]
fn back_up_everything_says_so_when_there_is_nothing_to_do() {
    let mut app = App::build(Config::default());
    app.rows = vec![Row {
        launcher: "retroarch".into(),
        launcher_id: Some(pandora_core::cli::Launcher::RetroArch),
        game: None,
        encrypted: false,
        name: "Celeste".into(),
        saves: 1,
        size: 1,
        last_backup: Some("today".into()),
        status: Status::Good,
    }];
    app.back_up_all();
    assert!(
        app.job.is_none(),
        "nothing is started when everything is backed up"
    );
    assert_eq!(
        app.message.as_deref(),
        Some("Everything is already backed up.")
    );
}

#[test]
fn back_up_everything_uses_the_games_it_already_found() {
    let mut app = App::build(Config::default());
    app.rows = vec![Row {
        launcher: "retroarch".into(),
        launcher_id: Some(pandora_core::cli::Launcher::RetroArch),
        // A save path that is not there: the job stops at once, so the test
        // writes nothing, but the game is never looked up again either.
        game: Some(pandora_core::Game::new(
            "Celeste",
            "/pandora-test/not-a-real-save-path",
        )),
        encrypted: false,
        name: "Celeste".into(),
        saves: 1,
        size: 1,
        last_backup: None,
        status: Status::Missing,
    }];

    app.back_up_all();

    assert!(
        app.job.is_some(),
        "a game the scan found is backed up without searching for it again"
    );
}

#[test]
fn back_up_everything_skips_rows_with_no_game() {
    let mut app = App::build(Config::default());
    app.rows = vec![Row {
        launcher: "retroarch".into(),
        launcher_id: Some(pandora_core::cli::Launcher::RetroArch),
        game: None,
        encrypted: false,
        name: "Celeste".into(),
        saves: 1,
        size: 1,
        last_backup: None,
        status: Status::Missing,
    }];

    app.back_up_all();

    assert!(app.job.is_none());
    assert_eq!(
        app.message.as_deref(),
        Some("Everything is already backed up.")
    );
}

#[test]
fn back_up_everything_refuses_to_overlap_other_work() {
    let mut app = App::build(Config::default());
    let (_tx, rx) = mpsc::channel();
    app.job = Some(Job {
        label: "busy".into(),
        receiver: rx,
    });
    app.back_up_all();
    assert_eq!(app.job.as_ref().unwrap().label, "busy");
}

#[test]
fn check_backups_refuses_to_overlap_other_work() {
    let mut app = App::build(Config::default());
    let (_tx, rx) = mpsc::channel();
    app.job = Some(Job {
        label: "busy".into(),
        receiver: rx,
    });
    app.verify_all();
    assert_eq!(app.job.as_ref().unwrap().label, "busy");
}

#[test]
fn back_up_everything_asks_for_a_password_when_encrypted() {
    let mut app = App::build(Config::default());
    app.config.backup.default_encrypt = true;
    app.rows = vec![Row {
        launcher: "retroarch".into(),
        launcher_id: Some(pandora_core::cli::Launcher::RetroArch),
        game: Some(pandora_core::Game::new(
            "Celeste",
            "/pandora-test/not-a-real-save-path",
        )),
        encrypted: false,
        name: "Celeste".into(),
        saves: 1,
        size: 1,
        last_backup: None,
        status: Status::Missing,
    }];

    app.back_up_all();

    assert_eq!(app.action, Some(PendingAction::BackupAll));
    assert!(
        app.job.is_none(),
        "the batch waits for the password instead of asking the terminal"
    );
}

#[test]
fn refreshing_does_not_interrupt_running_work() {
    let mut app = App::build(Config::default());
    let (_tx, rx) = mpsc::channel();
    app.job = Some(Job {
        label: "busy".into(),
        receiver: rx,
    });

    app.refresh();

    assert_eq!(app.job.as_ref().unwrap().label, "busy");
}
