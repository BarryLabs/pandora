#[cfg(test)]
mod key_hint_tests {
    use crate::state::Screen;
    use crate::ui::text::key_hints;

    #[test]
    fn every_screen_says_how_to_quit_and_go_back() {
        for screen in [
            Screen::Dashboard,
            Screen::Launchers,
            Screen::Games,
            Screen::Actions,
        ] {
            let hints = key_hints(screen);
            assert!(
                hints.contains("[q] quit"),
                "{screen:?} must offer quit: {hints}"
            );
        }
        // Every screen except the dashboard can go back, and says so the same way.
        for screen in [Screen::Launchers, Screen::Games, Screen::Actions] {
            assert!(
                key_hints(screen).contains("[Esc] back"),
                "{screen:?} must say Esc goes back"
            );
        }
    }

    #[test]
    fn the_same_key_is_worded_the_same_everywhere() {
        // The old footer said "Esc/b" on one screen and "Esc" on another.
        for screen in [Screen::Launchers, Screen::Games, Screen::Actions] {
            assert!(!key_hints(screen).contains("Esc/b"));
        }
    }
}
