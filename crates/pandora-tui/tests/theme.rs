#![allow(unsafe_code)] // `std::env::set_var` is unsafe in edition 2024.

//! Theme palettes. The theme names themselves are tested in `pandora-core`.

use pandora_core::theme::ThemeName;
use pandora_tui::theme::palette;

#[test]
fn palettes_differ_between_themes() {
    let palettes: Vec<_> = ThemeName::ALL.iter().map(|t| palette(*t)).collect();
    assert_ne!(palettes[0], palettes[1]);
    assert_ne!(palettes[1], palettes[2]);
    assert_ne!(palettes[0], palettes[2]);
}
