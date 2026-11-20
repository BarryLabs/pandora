//! Tests for backing up and checking everything at once.

use super::*;

#[test]
fn back_up_everything_says_so_when_there_is_nothing_to_do() {
    let mut app = App::build(Config::default());
    app.rows = vec![Row {
        launcher: "retroarch".into(),
        launcher_id: Some(pandora_core::cli::Launcher::RetroArch),
        save_path: None,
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
