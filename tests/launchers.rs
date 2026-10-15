use pandora::launchers::{
    Emulator,
    ares::Ares,
    azahar::Azahar,
    cemu::Cemu,
    citron::Citron,
    dolphin::Dolphin,
    duckstation::DuckStation,
    lutris::Lutris,
    mame::Mame,
    mednafen::Mednafen,
    mesen::Mesen,
    nestopia::Nestopia,
    ppsspp::Ppsspp,
    retroarch::RetroArch,
    rpcs3::Rpcs3,
    sameboy::SameBoy,
    scummvm::ScummVm,
    shadps4::Shadps4,
    steam::{self, Steam},
    torzu::Torzu,
    vita3k::Vita3k,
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
    assert!(games.iter().any(|g| g.name == "App 730 (Steam data)"));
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
    assert!(
        games
            .iter()
            .any(|g| g.name == "App 12345 (Proton documents)")
    );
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

    let games = steam::find_steam_save_folders(&base, None).unwrap();
    assert!(games.iter().any(|g| g.name == "App 730 (Steam data)"));
}

#[test]
fn steam_find_steam_save_folders_finds_proton_documents() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    let docs = base.join("steamapps/compatdata/12345/pfx/drive_c/users/steam/My Documents");
    fs::create_dir_all(&docs).unwrap();

    let games = steam::find_steam_save_folders(&base, None).unwrap();
    assert!(
        games
            .iter()
            .any(|g| g.name == "App 12345 (Proton documents)")
    );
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

#[test]
fn retroarch_default_saves_dir_is_found() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("retroarch");
    fs::create_dir_all(base.join("saves")).unwrap();
    fs::write(base.join("saves/Pokemon Red.srm"), "save").unwrap();
    fs::write(
        base.join("retroarch.cfg"),
        "savefile_directory = \"default\"\n",
    )
    .unwrap();

    let games = RetroArch::find_games(&base, None).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, vec!["Pokemon Red.srm"]);
}

#[test]
fn retroarch_honors_custom_savefile_directory() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("retroarch");
    let custom = temp.path().join("my-saves");
    fs::create_dir_all(base.join("saves")).unwrap();
    fs::write(base.join("saves/ignored.srm"), "x").unwrap();
    fs::create_dir_all(&custom).unwrap();
    fs::write(custom.join("Zelda.srm"), "save").unwrap();
    fs::write(
        base.join("retroarch.cfg"),
        format!("# comment\nsavefile_directory = \"{}\"\n", custom.display()),
    )
    .unwrap();

    let games = RetroArch::find_games(&base, None).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, vec!["Zelda.srm"]);
}

#[test]
fn retroarch_labels_sorted_core_folders() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("retroarch");
    fs::create_dir_all(base.join("saves/Gambatte")).unwrap();
    fs::write(base.join("saves/Gambatte/Pokemon Red.sav"), "a").unwrap();
    fs::write(base.join("saves/Unsorted.srm"), "b").unwrap();

    let games = RetroArch::find_games(&base, None).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();
    assert!(names.contains(&"Pokemon Red.sav [Gambatte]"));
    assert!(names.contains(&"Unsorted.srm"));
}

#[test]
fn retroarch_same_name_different_extension_stays_distinct() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("retroarch");
    fs::create_dir_all(base.join("saves")).unwrap();
    fs::write(base.join("saves/Game.srm"), "a").unwrap();
    fs::write(base.join("saves/Game.rtc"), "b").unwrap();

    let games = RetroArch::find_games(&base, None).unwrap();
    let mut names: Vec<_> = games.iter().map(|g| g.name.clone()).collect();
    names.sort();
    assert_eq!(names, vec!["Game.rtc", "Game.srm"]);
}

#[test]
fn retroarch_ignores_hidden_files_and_missing_saves_dir() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("retroarch");
    assert!(RetroArch::find_games(&base, None).unwrap().is_empty());

    fs::create_dir_all(base.join("saves")).unwrap();
    fs::write(base.join("saves/.DS_Store"), "junk").unwrap();
    assert!(RetroArch::find_games(&base, None).unwrap().is_empty());
}

#[test]
fn retroarch_validate_requires_config_or_saves() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("retroarch");
    fs::create_dir_all(&base).unwrap();
    assert!(!RetroArch::validate(&base));

    fs::write(base.join("retroarch.cfg"), "").unwrap();
    assert!(RetroArch::validate(&base));
}

#[test]
fn launcher_cli_names_round_trip() {
    use clap::ValueEnum;
    use pandora::cli::Launcher;

    // The name shown in output (and used in docs) must be accepted on the CLI.
    for launcher in Launcher::value_variants() {
        let name = launcher.to_string();
        assert_eq!(
            Launcher::from_str(&name, true).unwrap(),
            *launcher,
            "CLI rejects '{}'...",
            name
        );
    }
}

fn lutris_game_yml(name: &str, prefix: &std::path::Path) -> String {
    format!(
        "name: {}\nrunner: wine\ngame:\n  prefix: {}\n  exe: /games/setup.exe\n",
        name,
        prefix.display()
    )
}

#[test]
fn lutris_find_games_uses_prefix_as_save_location() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    let prefix = temp.path().join("Games/foo");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::create_dir_all(&prefix).unwrap();
    fs::write(
        base.join("games/foo-1.yml"),
        lutris_game_yml("Foo Game", &prefix),
    )
    .unwrap();

    let games = Lutris::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Foo Game");
    assert_eq!(games[0].save_path, prefix);
}

#[test]
fn lutris_skips_native_games_and_missing_prefixes() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::write(
        base.join("games/native-1.yml"),
        "name: Native\nrunner: linux\ngame:\n  exe: /games/native\n",
    )
    .unwrap();
    let gone = temp.path().join("does-not-exist");
    fs::write(
        base.join("games/gone-1.yml"),
        lutris_game_yml("Gone", &gone),
    )
    .unwrap();

    assert!(Lutris::find_games(&base, None).unwrap().is_empty());
}

#[test]
fn lutris_games_sharing_a_prefix_produce_one_entry() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    let prefix = temp.path().join("shared");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::create_dir_all(&prefix).unwrap();
    fs::write(
        base.join("games/a-1.yml"),
        lutris_game_yml("Alpha", &prefix),
    )
    .unwrap();
    fs::write(base.join("games/b-2.yml"), lutris_game_yml("Beta", &prefix)).unwrap();

    let games = Lutris::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Alpha");
}

#[test]
fn lutris_name_falls_back_to_file_stem() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    let prefix = temp.path().join("p");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::create_dir_all(&prefix).unwrap();
    let yml = format!("runner: wine\ngame:\n  prefix: {}\n", prefix.display());
    fs::write(base.join("games/some-slug-3.yml"), yml).unwrap();

    let games = Lutris::find_games(&base, None).unwrap();
    assert_eq!(games[0].name, "some-slug-3");
}

#[test]
fn lutris_malformed_game_file_is_an_error() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::write(base.join("games/broken-1.yml"), "name: [unclosed\n").unwrap();

    let err = Lutris::find_games(&base, None)
        .err()
        .expect("should fail...");
    assert!(format!("{:#}", err).contains("broken-1.yml"));
}

#[test]
fn lutris_validate_requires_games_dir() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    fs::create_dir_all(&base).unwrap();
    assert!(!Lutris::validate(&base));
    fs::create_dir_all(base.join("games")).unwrap();
    assert!(Lutris::validate(&base));
}

fn names_of(games: &[pandora::Game]) -> Vec<String> {
    let mut names: Vec<String> = games.iter().map(|g| g.name.clone()).collect();
    names.sort();
    names
}

#[test]
fn scummvm_lists_save_slots_and_skips_timestamps() {
    let temp = tempfile::tempdir().unwrap();
    let saves = temp.path().join("saves");
    fs::create_dir_all(&saves).unwrap();
    fs::write(saves.join("monkey.000"), "a").unwrap();
    fs::write(saves.join("monkey.001"), "b").unwrap();
    fs::write(saves.join("timestamps"), "c").unwrap();
    fs::write(saves.join(".hidden"), "d").unwrap();

    let games = ScummVm::find_games(&saves, None).unwrap();
    assert_eq!(names_of(&games), vec!["monkey.000", "monkey.001"]);
}

#[test]
fn scummvm_validate_requires_directory() {
    let temp = tempfile::tempdir().unwrap();
    assert!(!ScummVm::validate(&temp.path().join("missing")));
    assert!(ScummVm::validate(temp.path()));
}

#[test]
fn mednafen_finds_sav_files_only() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("mednafen");
    fs::create_dir_all(base.join("sav")).unwrap();
    fs::create_dir_all(base.join("mcs")).unwrap();
    fs::write(base.join("sav/Zelda.sav"), "a").unwrap();
    fs::write(base.join("sav/Metroid.ram"), "b").unwrap();
    fs::write(base.join("mcs/Zelda.mc0"), "state").unwrap();

    let games = Mednafen::find_games(&base, None).unwrap();
    assert_eq!(names_of(&games), vec!["Metroid.ram", "Zelda.sav"]);
}

#[test]
fn mednafen_validate_requires_sav_directory() {
    let temp = tempfile::tempdir().unwrap();
    assert!(!Mednafen::validate(temp.path()));
    fs::create_dir_all(temp.path().join("sav")).unwrap();
    assert!(Mednafen::validate(temp.path()));
}

#[test]
fn mame_machine_folders_and_single_nv_files_are_entries() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("mame");
    fs::create_dir_all(base.join("nvram/pacman")).unwrap();
    fs::write(base.join("nvram/pacman/maincpu.nv"), "a").unwrap();
    fs::write(base.join("nvram/robby.nv"), "b").unwrap();

    let games = Mame::find_games(&base, None).unwrap();
    assert_eq!(names_of(&games), vec!["pacman", "robby.nv"]);
}

#[test]
fn mame_without_nvram_folder_has_no_games() {
    let temp = tempfile::tempdir().unwrap();
    assert!(Mame::find_games(temp.path(), None).unwrap().is_empty());
    assert!(!Mame::validate(temp.path()));
}

#[test]
fn vita3k_lists_title_saves_and_labels_other_users() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("Vita3K");
    fs::create_dir_all(base.join("ux0/user/00/savedata/PCSE00001")).unwrap();
    fs::create_dir_all(base.join("ux0/user/01/savedata/PCSE00002")).unwrap();

    let games = Vita3k::find_games(&base, None).unwrap();
    assert_eq!(names_of(&games), vec!["PCSE00001", "PCSE00002 [user 01]"]);
}

#[test]
fn vita3k_ignores_loose_files_in_savedata() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("Vita3K");
    fs::create_dir_all(base.join("ux0/user/00/savedata")).unwrap();
    fs::write(base.join("ux0/user/00/savedata/readme.txt"), "x").unwrap();

    assert!(Vita3k::find_games(&base, None).unwrap().is_empty());
}

#[test]
fn vita3k_validate_requires_ux0() {
    let temp = tempfile::tempdir().unwrap();
    assert!(!Vita3k::validate(temp.path()));
    fs::create_dir_all(temp.path().join("ux0")).unwrap();
    assert!(Vita3k::validate(temp.path()));
}

#[test]
fn ares_lists_save_files_in_saves_folder() {
    let temp = tempfile::tempdir().unwrap();
    let saves = temp.path().join("saves");
    fs::create_dir_all(saves.join("subfolder")).unwrap();
    fs::write(saves.join("game.sav"), "a").unwrap();

    let games = Ares::find_games(&saves, None).unwrap();
    assert_eq!(names_of(&games), vec!["game.sav"]);
}

#[test]
fn ares_has_no_default_location() {
    // ares keeps saves beside the ROM unless a saves folder is set, so nothing is
    // searched automatically.
    assert!(Ares::candidate_paths().is_empty());
}

#[test]
fn azahar_linux_candidates_use_upstream_folder_names() {
    // Upstream keeps Azahar data in `azahar-emu`, not `azahar`.
    let names: Vec<String> = Azahar::candidate_paths()
        .iter()
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .collect();
    #[cfg(target_os = "linux")]
    {
        assert!(names.iter().any(|n| n == "azahar-emu"));
        assert!(names.iter().any(|n| n == "lime3ds-emu"));
        assert!(!names.iter().any(|n| n == "azahar"));
    }
    #[cfg(not(target_os = "linux"))]
    let _ = names;
}

#[test]
fn mesen_lists_save_files_in_saves_folder() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("Mesen2");
    fs::create_dir_all(home.join("Saves")).unwrap();
    fs::write(home.join("Saves/Zelda.srm"), "a").unwrap();
    fs::write(home.join("Saves/.hidden"), "b").unwrap();

    let games = Mesen::find_games(&home, None).unwrap();
    assert_eq!(names_of(&games), vec!["Zelda.srm"]);
}

#[test]
fn mesen_validate_requires_saves_folder() {
    let temp = tempfile::tempdir().unwrap();
    assert!(!Mesen::validate(temp.path()));
    fs::create_dir_all(temp.path().join("Saves")).unwrap();
    assert!(Mesen::validate(temp.path()));
}

#[test]
fn nestopia_lists_sav_files_in_chosen_folder() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("Metroid.sav"), "a").unwrap();

    let games = Nestopia::find_games(temp.path(), None).unwrap();
    assert_eq!(names_of(&games), vec!["Metroid.sav"]);
    assert!(Nestopia::candidate_paths().is_empty());
}

#[test]
fn sameboy_finds_sav_only_when_rom_sits_beside_it() {
    let temp = tempfile::tempdir().unwrap();
    let lib = temp.path().join("roms");
    fs::create_dir_all(lib.join("Pokemon")).unwrap();
    fs::write(lib.join("Pokemon/red.gb"), "rom").unwrap();
    fs::write(lib.join("Pokemon/red.sav"), "save").unwrap();
    fs::write(lib.join("orphan.sav"), "save").unwrap();

    let games = SameBoy::find_games(&lib, None).unwrap();
    assert_eq!(names_of(&games), vec!["Pokemon/red.sav"]);
}

#[test]
fn sameboy_accepts_uppercase_gbc_roms() {
    let temp = tempfile::tempdir().unwrap();
    let lib = temp.path().join("roms");
    fs::create_dir_all(&lib).unwrap();
    fs::write(lib.join("Game.GBC"), "rom").unwrap();
    fs::write(lib.join("Game.sav"), "save").unwrap();

    let games = SameBoy::find_games(&lib, None).unwrap();
    assert_eq!(names_of(&games), vec!["Game.sav"]);
}

fn write_app_manifest(base: &std::path::Path, app_id: &str, name: &str) {
    let steamapps = base.join("steamapps");
    fs::create_dir_all(&steamapps).unwrap();
    fs::write(
        steamapps.join(format!("appmanifest_{}.acf", app_id)),
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{}\"\n\t\"name\"\t\t\"{}\"\n\t\"installdir\"\t\t\"x\"\n}}\n",
            app_id, name
        ),
    )
    .unwrap();
}

#[test]
fn steam_save_entries_use_the_installed_game_name() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    fs::create_dir_all(base.join("userdata/12345/1374490")).unwrap();
    fs::create_dir_all(
        base.join("steamapps/compatdata/1374490/pfx/drive_c/users/steamuser/My Documents"),
    )
    .unwrap();
    write_app_manifest(&base, "1374490", "RuneScape: Dragonwilds");

    let games = steam::find_steam_save_folders(&base, None).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();
    assert!(names.contains(&"RuneScape: Dragonwilds (Steam data)"));
    assert!(names.contains(&"RuneScape: Dragonwilds (Proton documents)"));
    assert!(names.contains(&"RuneScape: Dragonwilds (Wine prefix)"));
}

#[test]
fn steam_save_entries_fall_back_to_title_database() {
    use pandora::titledb::TitleDb;
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    fs::create_dir_all(base.join("userdata/12345/400")).unwrap();

    let mut titles = std::collections::HashMap::new();
    titles.insert("steam:400".to_string(), "Portal".to_string());
    let db = TitleDb { titles };

    let games = steam::find_steam_save_folders(&base, Some(&db)).unwrap();
    assert!(games.iter().any(|g| g.name == "Portal (Steam data)"));
}

#[test]
fn steam_save_entries_with_the_same_name_get_the_app_id() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    fs::create_dir_all(base.join("userdata/12345/111")).unwrap();
    fs::create_dir_all(base.join("userdata/12345/222")).unwrap();
    write_app_manifest(&base, "111", "Same Name");
    write_app_manifest(&base, "222", "Same Name");

    let games = steam::find_steam_save_folders(&base, None).unwrap();
    let mut names: Vec<_> = games.iter().map(|g| g.name.clone()).collect();
    names.sort();
    assert_eq!(
        names,
        vec![
            "Same Name (Steam data) [111]",
            "Same Name (Steam data) [222]"
        ]
    );
}

#[test]
fn steam_save_entries_find_names_in_other_libraries() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    let other = temp.path().join("games-drive");
    fs::create_dir_all(base.join("userdata/12345/400")).unwrap();
    fs::create_dir_all(base.join("steamapps")).unwrap();
    write_app_manifest(&other, "400", "Portal");
    fs::write(
        base.join("steamapps/libraryfolders.vdf"),
        format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
            base.display(),
            other.display()
        ),
    )
    .unwrap();

    let games = steam::find_steam_save_folders(&base, None).unwrap();
    assert!(games.iter().any(|g| g.name == "Portal (Steam data)"));
}

#[test]
fn dolphin_wii_titles_are_named_by_decoded_game_code() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("dolphin");
    // 52534245 is the hex of "RSBE".
    let title = base.join("Wii/title/00010000/52534245");
    fs::create_dir_all(&title).unwrap();

    let games = Dolphin::find_games(&base, None).unwrap();
    assert!(games.iter().any(|g| g.name == "RSBE"));
}

#[test]
fn dolphin_gamecube_saves_are_grouped_per_game_code() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("dolphin");
    let card = base.join("GC/USA/Card A");
    fs::create_dir_all(&card).unwrap();
    fs::write(card.join("01-GMSE-super_mario_sunshine.gci"), "a").unwrap();
    fs::write(card.join("01-GMSE-better_sunshine_engine.gci"), "b").unwrap();
    fs::write(card.join("01-GZLE-WindWaker.gci"), "c").unwrap();

    let games = Dolphin::find_games(&base, None).unwrap();
    let mut names: Vec<_> = games.iter().map(|g| g.name.clone()).collect();
    names.sort();
    assert_eq!(names, vec!["GMSE", "GZLE"]);

    let gmse = games.iter().find(|g| g.name == "GMSE").unwrap();
    assert_eq!(gmse.save_path, card);
    assert_eq!(
        gmse.files.as_deref(),
        Some(
            &[
                "01-GMSE-better_sunshine_engine.gci".to_string(),
                "01-GMSE-super_mario_sunshine.gci".to_string(),
            ][..]
        )
    );
}

#[test]
fn dolphin_gamecube_title_database_names_the_group() {
    use pandora::titledb::TitleDb;
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("dolphin");
    let card = base.join("GC/USA/Card A");
    fs::create_dir_all(&card).unwrap();
    fs::write(card.join("01-GMSE-super_mario_sunshine.gci"), "a").unwrap();

    let mut titles = HashMap::new();
    titles.insert(
        "dolphin:gmse".to_string(),
        "Super Mario Sunshine".to_string(),
    );
    let config = pandora::config::Config {
        title_db: Some(TitleDb { titles }),
        ..Default::default()
    };

    let games = Dolphin::find_games(&base, Some(&config)).unwrap();
    assert!(games.iter().any(|g| g.name == "Super Mario Sunshine"));
}

#[test]
fn dolphin_same_game_on_two_cards_gets_the_card_name() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("dolphin");
    for card in ["Card A", "Card B"] {
        let dir = base.join("GC/USA").join(card);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("01-GMSE-super.gci"), "x").unwrap();
    }

    let games = Dolphin::find_games(&base, None).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, vec!["GMSE [USA Card A]", "GMSE [USA Card B]"]);
}
