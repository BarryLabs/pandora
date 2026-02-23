pub mod models;

pub mod cli;
// pub mod tui;
// pub mod gui;

pub mod backup;
pub mod crypto;
pub mod utils;

pub mod launchers {
    pub mod citra;
    pub mod dolphin;
    pub mod pcsx2;
    pub mod steam;
    pub mod torzu;
    pub mod yuzu;

    pub use crate::models::Game;
}
