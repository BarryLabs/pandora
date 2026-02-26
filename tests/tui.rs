#[test]
fn test_screen_flow_launcher_to_game_to_actions() {
    let mut app = App::new().unwrap();
    app.launchers = vec![(Launcher::Steam, "Steam".to_string())];

    assert_eq!(app.screen, Screen::Launchers);

    app.games = vec![Game {
        name: "Test".to_string(),
        save_path: PathBuf::new(),
    }];
    app.select().unwrap();
    assert_eq!(app.screen, Screen::Games);

    app.select().unwrap();
    assert_eq!(app.screen, Screen::Actions);
}

#[test]
fn test_go_back_from_actions_to_games_to_launchers() {
    let mut app = setup_actions_screen();

    app.go_back();
    assert_eq!(app.screen, Screen::Games);

    app.go_back();
    assert_eq!(app.screen, Screen::Launchers);
}

#[test]
fn test_go_back_clears_message() {
    let mut app = setup_actions_screen();
    app.message = Some("Error".to_string());
    app.go_back();
    assert!(app.message.is_none());
}
