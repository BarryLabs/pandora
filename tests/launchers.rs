use pandora::launchers::{
    Emulator,
    cemu::Cemu,
    citron::Citron,
    dolphin::Dolphin,
    duckstation::DuckStation,
    ppsspp::Ppsspp,
    rpcs3::Rpcs3,
    shadps4::Shadps4,
    steam::{self, Steam},
    torzu::Torzu,
    yuzu::Yuzu,
};
use pandora::{config::Config, titledb::TitleDb};
use std::collections::HashMap;
use std::fs;

fn title_db_for_yuzu(id: &str, name: &str) -> TitleDb {
    let mut titles = HashMap::new();
    titles.insert(format!("yuzu:{}", id.to_lowercase()), name.to_string());
    TitleDb { titles }
}

#[test]
fn yuzu_find_games_detects_save_folders() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("yuzu");
    let save = base.join("nand/user/save/0100000000010000");
    fs::create_dir_all(&save).unwrap();
    fs::write(save.join("data.bin"), "save").unwrap();

    let games = Yuzu::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Switch_0100000000010000");
    assert!(games[0].save_path.is_dir());
}

#[test]
fn yuzu_find_games_resolves_title_db() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("yuzu");
    let save = base.join("nand/user/save/0100000000010000");
    fs::create_dir_all(&save).unwrap();

    let config = Config {
        title_db: Some(title_db_for_yuzu("0100000000010000", "Zelda")),
        ..Default::default()
    };

    let games = Yuzu::find_games(&base, Some(&config)).unwrap();
    assert_eq!(games[0].name, "Zelda [0100000000010000]");
}

#[test]
fn yuzu_find_games_returns_empty_when_no_saves() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("yuzu");
    fs::create_dir_all(base.join("nand/user/save")).unwrap();

    let games = Yuzu::find_games(&base, None).unwrap();
    assert!(games.is_empty());
}

#[test]
fn citron_find_games_uses_title_db_when_available() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("citron");
    let save = base.join("nand/user/save/0100AAAABBBB0000");
    fs::create_dir_all(&save).unwrap();

    let mut titles = HashMap::new();
    titles.insert(
        "citron:0100aaaabbbb0000".to_string(),
        "Test Game".to_string(),
    );
    let config = Config {
        title_db: Some(TitleDb { titles }),
        ..Default::default()
    };

    let games = Citron::find_games(&base, Some(&config)).unwrap();
    assert_eq!(games[0].name, "Test Game [0100AAAABBBB0000]");
}

#[test]
fn citron_find_games_falls_back_to_id_name() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("citron");
    let save = base.join("nand/user/save/0100AAAABBBB0000");
    fs::create_dir_all(&save).unwrap();

    let games = Citron::find_games(&base, None).unwrap();
    assert_eq!(games[0].name, "Switch_0100AAAABBBB0000");
}

#[test]
fn torzu_find_games_resolves_title_db() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("torzu");
    let save = base.join("nand/user/save/0100CCCC00000000");
    fs::create_dir_all(&save).unwrap();

    let mut titles = HashMap::new();
    titles.insert(
        "torzu:0100cccc00000000".to_string(),
        "Torzu Game".to_string(),
    );
    let config = Config {
        title_db: Some(TitleDb { titles }),
        ..Default::default()
    };

    let games = Torzu::find_games(&base, Some(&config)).unwrap();
    assert_eq!(games[0].name, "Torzu Game [0100CCCC00000000]");
}

#[test]
fn cemu_find_games_filters_hex_title_ids() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("cemu");
    let good = base.join("mlc01/usr/save/80000001/00050000101C9500");
    let bad = base.join("mlc01/usr/save/80000001/not_a_title");
    fs::create_dir_all(&good).unwrap();
    fs::create_dir_all(&bad).unwrap();

    let games = Cemu::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "WiiU_00050000101C9500");
}

#[test]
fn dolphin_find_games_detects_gc_cards_and_regions() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("dolphin");
    let card_a = base.join("GC/Card A");
    let region_card = base.join("GC/USA/Card 1");
    fs::create_dir_all(&card_a).unwrap();
    fs::create_dir_all(&region_card).unwrap();

    let games = Dolphin::find_games(&base, None).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();
    assert!(names.contains(&"GC_Card_A"));
    assert!(names.contains(&"GC_USA_Card_1"));
}

#[test]
fn dolphin_validate_requires_gc_or_wii() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("dolphin");
    assert!(!Dolphin::validate(&base));
    fs::create_dir_all(base.join("GC")).unwrap();
    assert!(Dolphin::validate(&base));
}

#[test]
fn dolphin_find_games_detects_gba_saves() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("dolphin");
    let gba_saves = base.join("GBA/Saves");
    fs::create_dir_all(&gba_saves).unwrap();
    fs::write(gba_saves.join("game.sav"), "").unwrap();

    let games = Dolphin::find_games(&base, None).unwrap();
    assert!(games.iter().any(|g| g.name == "GBA_game"));
}

#[test]
fn dolphin_find_games_detects_wii_titles() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("dolphin");
    let title = base.join("Wii/title/00010000/52534245");
    fs::create_dir_all(&title).unwrap();

    let games = Dolphin::find_games(&base, None).unwrap();
    assert!(games.iter().any(|g| g.name == "Wii_0001000052534245"));
}

#[test]
fn rpcs3_find_games_detects_savedata() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("rpcs3");
    let save = base.join("dev_hdd0/home/00000001/savedata/NPXX99999");
    fs::create_dir_all(&save).unwrap();

    let games = Rpcs3::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "PS3_NPXX99999");
}

#[test]
fn shadps4_find_games_detects_user_savedata() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("shadps4");
    let save = base.join("user/savedata/CUSA00001");
    fs::create_dir_all(&save).unwrap();

    let games = Shadps4::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "PS4_CUSA00001");
}

#[test]
fn ppsspp_find_games_detects_savedata_folders() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("ppsspp");
    let save = base.join("PSP/SAVEDATA/ULES00001");
    fs::create_dir_all(&save).unwrap();

    let games = Ppsspp::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "PSP_ULES00001");
}

#[test]
fn duckstation_find_games_detects_top_level_save_paths() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("duckstation");
    fs::create_dir_all(base.join("memcards")).unwrap();
    fs::create_dir_all(base.join("savestates")).unwrap();

    let games = DuckStation::find_games(&base, None).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();
    assert!(names.contains(&"MemoryCards"));
    assert!(names.contains(&"SaveStates"));
}

#[test]
fn steam_find_games_saves_mode_detects_userdata() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    let userdata = base.join("userdata/12345/730");
    fs::create_dir_all(&userdata).unwrap();

    let mut config = Config::default();
    config.backup.steam_mode = pandora::config::SteamMode::Saves;

    let games = Steam::find_games(&base, Some(&config)).unwrap();
    assert!(games.iter().any(|g| g.name == "Steam_730"));
}

#[test]
fn steam_find_games_saves_mode_detects_proton_prefix() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    let docs = base.join("steamapps/compatdata/12345/pfx/drive_c/users/steam/My Documents");
    fs::create_dir_all(&docs).unwrap();

    let mut config = Config::default();
    config.backup.steam_mode = pandora::config::SteamMode::Saves;

    let games = Steam::find_games(&base, Some(&config)).unwrap();
    assert!(games.iter().any(|g| g.name == "Proton_12345"));
}

#[test]
fn steam_is_steam_library_needs_common_dir() {
    let temp = tempfile::tempdir().unwrap();
    assert!(!steam::is_steam_library(temp.path()));
    fs::create_dir_all(temp.path().join("steamapps/common")).unwrap();
    assert!(steam::is_steam_library(temp.path()));
}

#[test]
fn steam_normalize_library_handles_steamapps_parent() {
    let temp = tempfile::tempdir().unwrap();
    let lib = temp.path().join("Steam");
    fs::create_dir_all(lib.join("steamapps/common")).unwrap();

    assert_eq!(
        steam::normalize_library(lib.join("steamapps"))
            .unwrap()
            .file_name(),
        lib.file_name()
    );
}

#[test]
fn steam_find_steam_save_folders_finds_userdata() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    fs::create_dir_all(base.join("userdata/12345/730")).unwrap();

    let games = steam::find_steam_save_folders(&base).unwrap();
    assert!(games.iter().any(|g| g.name == "Steam_730"));
}

#[test]
fn steam_find_steam_save_folders_finds_proton_documents() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    let docs = base.join("steamapps/compatdata/12345/pfx/drive_c/users/steam/My Documents");
    fs::create_dir_all(&docs).unwrap();

    let games = steam::find_steam_save_folders(&base).unwrap();
    assert!(games.iter().any(|g| g.name == "Proton_12345"));
}

#[test]
fn steam_find_common_directories_lists_installed_games() {
    let temp = tempfile::tempdir().unwrap();
    let common = temp.path().join("steamapps/common");
    fs::create_dir_all(common.join("Hades")).unwrap();
    fs::create_dir_all(common.join("Proton 9.0")).unwrap();

    let games = steam::find_common_directories(&[temp.path().to_path_buf()]).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();
    assert!(names.contains(&"Hades"));
    assert!(!names.contains(&"Proton 9.0"));
}
