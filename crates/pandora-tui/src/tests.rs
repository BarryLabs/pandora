//! Tests for the parts of the interface that are easy to get wrong.

use crate::app::App;
use crate::state::PopupMode;
use crossterm::event::KeyCode;
use pandora_core::backup;
use pandora_core::cli::Launcher;
use pandora_core::config::{Config, EmulatorPaths, EncryptionSettings};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// Build an app with one launcher and one game, and a locked backup for it.
fn app_with_a_locked_backup() -> (tempfile::TempDir, App) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();

    let xemu = root.join("xemu");
    fs::create_dir_all(&xemu).unwrap();
    fs::write(xemu.join("xbox_hdd.qcow2"), "save").unwrap();

    let config = Config {
        paths: EmulatorPaths {
            xemu: Some(xemu),
            backup_dir: Some(root.join("backups")),
            ..Default::default()
        },
        // The cheapest password settings, so the tests do not spend minutes
        // deriving a key.
        encryption: EncryptionSettings {
            argon_memory: 32,
            argon_iterations: 1,
        },
        ..Default::default()
    };

    let mut app = App::with_config(config);

    let index = app
        .launchers
        .iter()
        .position(|(launcher, _)| *launcher == Launcher::Xemu)
        .expect("the xemu launcher was not found");
    app.selected_launcher = index;

    app.select();
    app.select();

    let game = app.selected_game().expect("no game was found").clone();
    backup::backup_entry(
        &app.config,
        Launcher::Xemu,
        &game,
        None,
        true,
        false,
        Some("secret"),
    )
    .unwrap();

    (temp, app)
}

/// Wait for the work in the background to finish.
fn wait(app: &mut App) {
    for _ in 0..2000 {
        app.check_job();
        if app.job.is_none() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Restoring a locked backup has to ask for the password.
#[test]
fn restoring_a_locked_backup_asks_for_the_password() {
    let (_temp, mut app) = app_with_a_locked_backup();

    app.handle_action_keys(KeyCode::Char('2')).unwrap();

    assert!(
        app.show_popup,
        "the password popup was never opened, so the restore could not happen"
    );
    assert_eq!(app.popup_mode, PopupMode::Decrypt);

    app.handle_popup_input(KeyCode::Char('s')).unwrap();
    app.handle_popup_input(KeyCode::Char('e')).unwrap();
    assert_eq!(app.popup_input, "se");
}

/// A locked backup can be restored once the password is given.
#[test]
fn a_locked_backup_is_restored_with_the_password() {
    let (_temp, mut app) = app_with_a_locked_backup();

    app.handle_action_keys(KeyCode::Char('2')).unwrap();
    for key in "secret".chars() {
        app.handle_popup_input(KeyCode::Char(key)).unwrap();
    }
    app.handle_popup_input(KeyCode::Enter).unwrap();
    wait(&mut app);

    match &app.popup_mode {
        PopupMode::Result { message, is_error } => {
            assert!(!is_error, "the restore failed: {message}");
        }
        other => panic!("expected a result popup, got {other:?}"),
    }
}

/// The settings can say every backup is locked.
#[test]
fn the_settings_can_make_every_backup_locked() {
    let (_temp, mut app) = app_with_a_locked_backup();
    app.config.backup.default_encrypt = true;

    app.handle_action_keys(KeyCode::Char('1')).unwrap();

    assert!(app.show_popup);
    assert_eq!(
        app.popup_mode,
        PopupMode::Encrypt,
        "the password should be asked for straight away"
    );
}

/// A plain backup is made without asking anything.
#[test]
fn a_plain_backup_is_made_without_asking() {
    let (_temp, mut app) = app_with_a_locked_backup();

    app.handle_action_keys(KeyCode::Char('1')).unwrap();
    assert_eq!(app.popup_mode, PopupMode::ConfirmEncrypt);

    app.handle_popup_input(KeyCode::Char('n')).unwrap();
    wait(&mut app);

    match &app.popup_mode {
        PopupMode::Result { message, is_error } => {
            assert!(!is_error, "the backup failed: {message}");
        }
        other => panic!("expected a result popup, got {other:?}"),
    }
}

/// The path of a save folder is never used as it is.
#[test]
fn a_save_path_is_not_built_from_a_game_name() {
    let temp = tempfile::tempdir().unwrap();
    let root: &Path = temp.path();

    let config = Config {
        paths: EmulatorPaths {
            backup_dir: Some(root.join("backups")),
            ..Default::default()
        },
        ..Default::default()
    };

    let dir = pandora_core::backup::backup_dir_path(&config, Launcher::Xemu, "..");
    assert_eq!(dir.file_name().unwrap(), "__");
}

/// Render the dashboard to a buffer, so it can be looked at.
fn show(app: &mut App, width: u16, height: u16) -> String {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|f| app.draw(f)).unwrap();

    let buffer = terminal.backend().buffer().clone();
    let mut out = String::new();
    for y in 0..height {
        let mut line = String::new();
        for x in 0..width {
            line.push_str(buffer[(x, y)].symbol());
        }
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// The dashboard shows what needs doing, and it can be read.
#[test]
fn the_dashboard_shows_what_needs_doing() {
    let (_temp, mut app) = app_with_a_locked_backup();

    app.dashboard = crate::app::Dashboard {
        games: 4,
        backups: 1,
        without_backup: 3,
        changed: 1,
        size: 42 * 1024 * 1024,
        items: vec![
            crate::app::DashboardItem {
                launcher: Launcher::Mame,
                game: "zaxxon".to_string(),
                kind: crate::app::ItemKind::NoBackup,
                changed: None,
            },
            crate::app::DashboardItem {
                launcher: Launcher::Mame,
                game: "galaga".to_string(),
                kind: crate::app::ItemKind::NoBackup,
                changed: None,
            },
            crate::app::DashboardItem {
                launcher: Launcher::Xemu,
                game: "Xemu".to_string(),
                kind: crate::app::ItemKind::Changed,
                changed: Some(std::time::SystemTime::now() - std::time::Duration::from_secs(7200)),
            },
        ],
        launchers: vec![
            crate::app::LauncherSummary {
                name: "🎛️ RetroArch".to_string(),
                games: 12,
                backed_up: 12,
            },
            crate::app::LauncherSummary {
                name: "🏛️ MAME".to_string(),
                games: 3,
                backed_up: 0,
            },
            crate::app::LauncherSummary {
                name: "❎ Xemu".to_string(),
                games: 1,
                backed_up: 1,
            },
        ],
        recent: vec![crate::app::RecentBackup {
            game: "Xemu".to_string(),
            created: "2026-11-20 16:12:33".to_string(),
        }],
    };

    app.screen = crate::state::Screen::Dashboard;

    let text = show(&mut app, 100, 30);
    println!("{text}");
    println!("--- 60 x 22 ---");
    println!("{}", show(&mut app, 60, 22));
    println!("--- 60 x 21 ---");
    println!("{}", show(&mut app, 60, 21));
    println!("--- 44 x 16 ---");
    println!("{}", show(&mut app, 44, 16));

    app.dashboard.items.clear();
    app.dashboard.without_backup = 0;
    app.dashboard.changed = 0;
    println!("--- all good ---");
    println!("{}", show(&mut app, 80, 22));

    assert!(text.contains("games"), "the numbers are shown");
    assert!(
        text.contains("zaxxon"),
        "the games that need a backup are listed"
    );
    assert!(text.contains("no backup yet"), "the reason is said");
    assert!(text.contains("Coverage"), "the coverage is shown");
    assert!(text.contains("MAME"), "each launcher is shown");
}

/// The dashboard takes the user to the game that is picked.
#[test]
fn the_dashboard_takes_the_user_to_a_game() {
    let (_temp, mut app) = app_with_a_locked_backup();

    app.dashboard = crate::app::Dashboard {
        games: 1,
        backups: 0,
        without_backup: 1,
        changed: 0,
        size: 0,
        items: vec![crate::app::DashboardItem {
            launcher: Launcher::Xemu,
            game: "Xemu".to_string(),
            kind: crate::app::ItemKind::NoBackup,
            changed: None,
        }],
        launchers: vec![],
        recent: vec![],
    };

    app.screen = crate::state::Screen::Dashboard;
    app.select();

    assert_eq!(app.screen, crate::state::Screen::Actions);
    assert_eq!(app.selected_game().map(|g| g.name.as_str()), Some("Xemu"));
}

/// The dashboard moves through the games that want attention.
#[test]
fn the_dashboard_moves_through_the_games() {
    let (_temp, mut app) = app_with_a_locked_backup();

    app.dashboard = crate::app::Dashboard {
        items: vec![
            crate::app::DashboardItem {
                launcher: Launcher::Xemu,
                game: "One".to_string(),
                kind: crate::app::ItemKind::NoBackup,
                changed: None,
            },
            crate::app::DashboardItem {
                launcher: Launcher::Xemu,
                game: "Two".to_string(),
                kind: crate::app::ItemKind::NoBackup,
                changed: None,
            },
        ],
        ..Default::default()
    };

    app.screen = crate::state::Screen::Dashboard;
    assert_eq!(app.dashboard_selected, 0);

    app.next();
    assert_eq!(app.dashboard_selected, 1);

    app.next();
    assert_eq!(app.dashboard_selected, 0, "it wraps around");

    app.previous();
    assert_eq!(app.dashboard_selected, 1);
}

/// Every launcher the engine knows about has a picture to go with it.
///
/// The two lists are in different places, so this keeps them together.
#[test]
fn every_launcher_has_a_picture() {
    for launcher in pandora_core::cli::all_launchers() {
        assert!(
            crate::app::LAUNCHER_EMOJI
                .iter()
                .any(|(known, _)| *known == launcher),
            "{launcher} has no picture"
        );
    }

    assert_eq!(
        crate::app::LAUNCHER_EMOJI.len(),
        pandora_core::cli::all_launchers().len(),
        "there are more pictures than launchers"
    );
}

/// The dashboard says one thing about the state of the backups, not several.
/// When everything is backed up, the words "backed up" appear once; when
/// something needs doing, the status line agrees with the list.
#[test]
fn the_dashboard_says_its_status_once() {
    let (_temp, mut app) = app_with_a_locked_backup();
    app.dashboard = crate::app::Dashboard {
        games: 4,
        backups: 4,
        without_backup: 0,
        changed: 0,
        ..Default::default()
    };
    app.screen = crate::state::Screen::Dashboard;

    let screen = show(&mut app, 110, 30);
    assert_eq!(
        screen.matches("all backed up").count(),
        1,
        "the good state is stated once:\n{screen}"
    );
    assert!(!screen.contains("Everything is backed up"));
    assert!(!screen.contains("everything is up to date"));
    assert!(!screen.contains("All good"));

    app.dashboard.without_backup = 1;
    app.dashboard.items = vec![crate::app::DashboardItem {
        launcher: Launcher::Mame,
        game: "zaxxon".to_string(),
        kind: crate::app::ItemKind::NoBackup,
        changed: None,
    }];
    let screen = show(&mut app, 110, 30);
    assert!(
        screen.contains("1 without a backup"),
        "the status line counts missing backups:\n{screen}"
    );
    assert!(!screen.contains("all backed up"));
}

/// Back up every game of one launcher, and list what happened.
#[test]
fn backing_up_every_game_reports_each_failure() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let xemu = root.join("xemu");
    fs::create_dir_all(&xemu).unwrap();

    let mut config = Config {
        paths: EmulatorPaths {
            xemu: Some(xemu.clone()),
            backup_dir: Some(root.join("backups")),
            ..Default::default()
        },
        encryption: EncryptionSettings {
            argon_memory: 32,
            argon_iterations: 1,
        },
        ..Default::default()
    };

    let save = xemu.join("xbox_hdd.qcow2");
    fs::write(&save, "save").unwrap();
    config.saves.insert(
        "xemu:Missing".to_string(),
        root.join("gone").join("xbox_hdd.qcow2"),
    );

    let app = App::with_config(config);
    let result = crate::handlers::backup_all(&app.config, Launcher::Xemu);

    match result {
        crate::app::JobResult::Failed(report) => {
            assert!(
                report.starts_with("Backed up 1 games, but 1 failed"),
                "{report}"
            );
            assert!(report.contains("Missing:"), "{report}");
            assert!(report.contains("nothing to back up"), "{report}");
        }
        crate::app::JobResult::Done(_) | crate::app::JobResult::Dashboard(_) => {
            panic!("a failure must be reported");
        }
    }

    let backups = backup::list_backups(&app.config, Launcher::Xemu, "Xemu").unwrap();
    assert_eq!(backups.len(), 1);
}

/// A job that is already running is reported rather than started twice.
#[test]
fn backing_up_every_game_refuses_while_another_job_runs() {
    let (_temp, mut app) = app_with_a_locked_backup();
    let (tx, rx) = std::sync::mpsc::channel();
    app.job = Some(crate::app::Job {
        label: "busy".to_string(),
        receiver: rx,
        spinner: 0,
    });

    app.backup_all_for_launcher();

    assert_eq!(
        app.job.as_ref().map(|j| j.label.as_str()),
        Some("busy"),
        "the running job must be left alone"
    );
    assert!(
        matches!(
            &app.popup_mode,
            crate::state::PopupMode::Result { message, .. } if message.contains("already running")
        ),
        "the user is told why nothing started"
    );
    drop(tx);
}
