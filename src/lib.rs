pub mod config;
pub mod models;

pub mod cli;
pub mod tui;

pub mod backup;
pub mod crypto;
pub mod utils;

pub mod launchers {
    pub mod cemu;
    pub mod citra;
    pub mod citron;
    pub mod dolphin;
    pub mod pcsx2;
    pub mod shadps4;
    pub mod steam;
    pub mod torzu;
    pub mod yuzu;
}
