use pandora_core::launchers::{
    Emulator,
    ares::Ares,
    azahar::Azahar,
    bottles::Bottles,
    cemu::Cemu,
    citron::Citron,
    dolphin::Dolphin,
    duckstation::DuckStation,
    eden::Eden,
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
use pandora_core::{config::Config, titledb::TitleDb};
use std::collections::HashMap;
use std::fs;

/// A launcher, the folder it needs, and how it says "yes".
type Case = (&'static str, fn(&std::path::Path) -> bool, &'static str);

fn title_db_for_yuzu(id: &str, name: &str) -> TitleDb {
    let mut titles = HashMap::new();
    titles.insert(format!("yuzu:{}", id.to_lowercase()), name.to_string());
    TitleDb { titles }
}

/// Each launcher needs its own folder before it has anything to offer.
#[test]
fn a_launcher_is_only_used_when_its_folder_is_there() {
    let temp = tempfile::tempdir().unwrap();

    let cases: Vec<Case> = vec![
        ("azahar", Azahar::validate, "sdmc"),
        ("dolphin", Dolphin::validate, "GC"),
        ("eden", Eden::validate, "nand/user/save"),
        ("lutris", Lutris::validate, "games"),
        ("mame", Mame::validate, "nvram"),
        ("mednafen", Mednafen::validate, "sav"),
        ("mesen", Mesen::validate, "Saves"),
        ("retroarch", RetroArch::validate, "saves"),
        ("vita3k", Vita3k::validate, "ux0"),
        ("yuzu", Yuzu::validate, "nand/user/save"),
    ];

    for (name, validate, needed) in cases {
        let base = temp.path().join(name);
        fs::create_dir_all(&base).unwrap();
        assert!(
            !validate(&base),
            "{name} should not be used without {needed}..."
        );

        if !needed.is_empty() {
            fs::create_dir_all(base.join(needed)).unwrap();
        }
        assert!(
            validate(&base),
            "{name} should be used once {needed} is there..."
        );
    }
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
fn citron_uses_the_title_database_and_falls_back_to_the_id() {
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

    let games = Citron::find_games(&base, None).unwrap();
    assert_eq!(games[0].name, "Switch_0100AAAABBBB0000");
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
fn eden_finds_the_folders_its_forks_use() {
    let names: Vec<String> = Eden::candidate_paths()
        .iter()
        .filter_map(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_string())
        })
        .collect();

    assert!(names.iter().any(|name| name == "eden"));
    assert!(names.iter().any(|name| name == "lichii"));
    assert!(names.iter().any(|name| name == "fritchii"));
}

#[test]
fn eden_find_games_detects_save_folders() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("eden");
    let save = base.join("nand/user/save/0000000000000000/0100DDDD00000000");
    fs::create_dir_all(&save).unwrap();
    fs::write(save.join("data.bin"), "save").unwrap();

    let games = Eden::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Switch_0100DDDD00000000");
    assert_eq!(games[0].save_path, save);
}

#[test]
fn eden_finds_the_saves_inside_a_profile() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("eden");
    let save = base
        .join("nand/user/save/0000000000000000/125D2DBAEBDEB11000296E1E1ECBF401/0100DDDD00000000");
    fs::create_dir_all(&save).unwrap();
    fs::write(save.join("data.bin"), "save").unwrap();

    let games = Eden::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Switch_0100DDDD00000000");
    assert_eq!(games[0].save_path, save);
}

#[test]
fn eden_accepts_a_switch_2_title_id() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("eden");
    let save = base.join("nand/user/save/0000000000000000/0400C3F00006E000");
    fs::create_dir_all(&save).unwrap();

    let games = Eden::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Switch_0400C3F00006E000");
}

#[test]
fn eden_uses_the_title_database() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("eden");
    let save = base.join("nand/user/save/0000000000000000/0100DDDD00000000");
    fs::create_dir_all(&save).unwrap();

    let mut titles = HashMap::new();
    titles.insert("eden:0100dddd00000000".to_string(), "Eden Game".to_string());
    let config = Config {
        title_db: Some(TitleDb { titles }),
        ..Default::default()
    };

    let games = Eden::find_games(&base, Some(&config)).unwrap();
    assert_eq!(games[0].name, "Eden Game [0100DDDD00000000]");
}

#[test]
fn eden_keeps_the_profiles_of_one_game_apart() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("eden");
    let saves = base.join("nand/user/save/0000000000000000");

    for profile in [
        "00000000000000000000000000000001",
        "125D2DBAEBDEB11000296E1E1ECBF401",
    ] {
        fs::create_dir_all(saves.join(profile).join("0100DDDD00000000")).unwrap();
    }

    let mut names: Vec<_> = Eden::find_games(&base, None)
        .unwrap()
        .into_iter()
        .map(|game| game.name)
        .collect();
    names.sort();

    assert_eq!(names.len(), 2);
    assert!(names[0].contains("(profile 00000000"));
    assert!(names[1].contains("(profile 125D2DBA"));
}

#[test]
fn eden_finds_a_portable_install() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("eden");
    let save = base.join("user/nand/user/save/0000000000000000/0100DDDD00000000");
    fs::create_dir_all(&save).unwrap();

    assert!(Eden::validate(&base));

    let games = Eden::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].save_path, save);
}

#[test]
fn eden_ignores_folders_that_are_not_titles() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("eden");
    let saves = base.join("nand/user/save/0000000000000000");

    fs::create_dir_all(saves.join("cache")).unwrap();
    fs::create_dir_all(saves.join("0100DDDD00000000")).unwrap();

    let games = Eden::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Switch_0100DDDD00000000");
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
    config.backup.steam_mode = pandora_core::config::SteamMode::Saves;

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
    config.backup.steam_mode = pandora_core::config::SteamMode::Saves;

    let games = Steam::find_games(&base, Some(&config)).unwrap();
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
fn retroarch_reads_the_save_folder_from_its_config_file() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("retroarch");
    let custom = temp.path().join("my-saves");
    fs::create_dir_all(base.join("saves")).unwrap();
    fs::create_dir_all(&custom).unwrap();
    fs::write(base.join("saves/ignored.srm"), "x").unwrap();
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
fn launcher_names_round_trip() {
    use pandora_core::cli::{Launcher, all_launchers};

    for launcher in all_launchers() {
        for name in [launcher.to_string(), launcher.label().to_string()] {
            assert_eq!(
                name.parse::<Launcher>().unwrap(),
                launcher,
                "a launcher does not accept its own name '{name}'"
            );
        }
    }
}

fn lutris_game_yml(name: &str, prefix: &std::path::Path) -> String {
    format!(
        "name: {}\nrunner: wine\ngame:\n  prefix: {}\n  exe: drive_c/games/setup.exe\n",
        name,
        prefix.display()
    )
}

/// A prefix with a save folder in it, the way a Wine game keeps them.
fn prefix_with_saves(prefix: &std::path::Path, vendor: &str, game: &str) {
    let saves = prefix.join(format!(
        "drive_c/users/steamuser/AppData/LocalLow/{vendor}/{game}"
    ));
    fs::create_dir_all(&saves).unwrap();
    fs::write(saves.join("profile.dat"), "save").unwrap();
}

#[test]
fn lutris_finds_the_saves_inside_a_prefix() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    let prefix = temp.path().join("Games/foo");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::create_dir_all(&prefix).unwrap();
    prefix_with_saves(&prefix, "Battlestate Games", "Escape from Tarkov");
    fs::write(
        base.join("games/foo-1.yml"),
        lutris_game_yml("Escape from Tarkov", &prefix),
    )
    .unwrap();

    let games = Lutris::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Escape from Tarkov");
    assert!(
        games[0]
            .save_path
            .ends_with("LocalLow/Battlestate Games/Escape from Tarkov")
    );
}

#[test]
fn lutris_leaves_out_the_game_files() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    let prefix = temp.path().join("Games/foo");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::create_dir_all(prefix.join("drive_c/Games/Big Game")).unwrap();
    fs::write(
        base.join("games/foo-1.yml"),
        lutris_game_yml("Big Game", &prefix),
    )
    .unwrap();

    assert!(Lutris::find_games(&base, None).unwrap().is_empty());
}

#[test]
fn lutris_leaves_out_store_games() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    let prefix = temp.path().join("Games/foo");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::create_dir_all(&prefix).unwrap();
    prefix_with_saves(&prefix, "Company", "Foo Game");
    fs::write(
        base.join("games/foo-1.yml"),
        format!(
            "name: Foo Game\nservice: steam\ngame:\n  prefix: {}\n",
            prefix.display()
        ),
    )
    .unwrap();

    assert!(Lutris::find_games(&base, None).unwrap().is_empty());
}

#[test]
fn lutris_leaves_out_caches_and_logs() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    let prefix = temp.path().join("Games/foo");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::create_dir_all(&prefix).unwrap();
    let cache = prefix.join("drive_c/users/steamuser/AppData/Local/Company/Foo Game/Cache");
    fs::create_dir_all(&cache).unwrap();
    fs::write(
        base.join("games/foo-1.yml"),
        lutris_game_yml("Foo Game", &prefix),
    )
    .unwrap();

    assert!(Lutris::find_games(&base, None).unwrap().is_empty());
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
fn lutris_malformed_game_file_is_an_error() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("lutris");
    fs::create_dir_all(base.join("games")).unwrap();
    fs::write(base.join("games/broken-1.yml"), "name: [unclosed\n").unwrap();

    let err = Lutris::find_games(&base, None).expect_err("should fail...");
    assert!(format!("{err:#}").contains("broken-1.yml"));
}

/// The game definitions live in the data folder, not the settings one.
#[test]
fn lutris_looks_in_the_data_folder() {
    let candidates = Lutris::candidate_paths();
    let data = dirs::data_dir().unwrap().join("lutris");
    assert!(candidates.contains(&data));
}

fn names_of(games: &[pandora_core::Game]) -> Vec<String> {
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
fn vita3k_lists_title_folders_and_labels_other_users() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("Vita3K");
    fs::create_dir_all(base.join("ux0/user/00/savedata/PCSE00001")).unwrap();
    fs::create_dir_all(base.join("ux0/user/01/savedata/PCSE00002")).unwrap();
    fs::write(base.join("ux0/user/00/savedata/loose.bin"), "x").unwrap();

    let games = Vita3k::find_games(&base, None).unwrap();
    let names = names_of(&games);
    assert!(names.contains(&"PCSE00001".to_string()));
    assert!(names.contains(&"PCSE00002 [user 01]".to_string()));
    assert_eq!(names.len(), 2, "loose files are not entries...");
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
    assert_eq!(Ares::candidate_paths(), [] as [std::path::PathBuf; 0]);
}

#[test]
fn azahar_linux_candidates_use_upstream_folder_names() {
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
fn nestopia_lists_sav_files_in_chosen_folder() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("Metroid.sav"), "a").unwrap();

    let games = Nestopia::find_games(temp.path(), None).unwrap();
    assert_eq!(names_of(&games), vec!["Metroid.sav"]);
    assert_eq!(Nestopia::candidate_paths(), [] as [std::path::PathBuf; 0]);
}

#[test]
fn sameboy_only_takes_a_save_when_a_rom_sits_beside_it() {
    let temp = tempfile::tempdir().unwrap();
    let lib = temp.path().join("roms");
    fs::create_dir_all(lib.join("Pokemon")).unwrap();
    fs::write(lib.join("Pokemon/red.gb"), "rom").unwrap();
    fs::write(lib.join("Pokemon/red.sav"), "save").unwrap();
    fs::write(lib.join("orphan.sav"), "save").unwrap();
    fs::write(lib.join("Upper.GBC"), "rom").unwrap();
    fs::write(lib.join("Upper.sav"), "save").unwrap();

    let games = SameBoy::find_games(&lib, None).unwrap();
    assert_eq!(names_of(&games), vec!["Pokemon/red.sav", "Upper.sav"]);
}
fn write_app_manifest(base: &std::path::Path, app_id: &str, name: &str) {
    let steamapps = base.join("steamapps");
    fs::create_dir_all(&steamapps).unwrap();
    fs::write(
        steamapps.join(format!("appmanifest_{app_id}.acf")),
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{app_id}\"\n\t\"name\"\t\t\"{name}\"\n\t\"installdir\"\t\t\"x\"\n}}\n"
        ),
    )
    .unwrap();
}

#[test]
fn steam_entries_are_named_after_the_installed_game_or_the_title_database() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    fs::create_dir_all(base.join("userdata/1/730")).unwrap();
    write_app_manifest(&base, "730", "Counter-Strike 2");

    let games = steam::find_steam_save_folders(&base, None).unwrap();
    assert!(
        games
            .iter()
            .any(|g| g.name == "Counter-Strike 2 (Steam data)"),
        "{:?}",
        games.iter().map(|g| &g.name).collect::<Vec<_>>()
    );

    let mut titles = HashMap::new();
    titles.insert("steam:999".to_string(), "From The Database".to_string());
    fs::create_dir_all(base.join("userdata/1/999")).unwrap();
    let games = steam::find_steam_save_folders(&base, Some(&TitleDb { titles })).unwrap();
    assert!(
        games
            .iter()
            .any(|g| g.name == "From The Database (Steam data)"),
        "{:?}",
        games.iter().map(|g| &g.name).collect::<Vec<_>>()
    );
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
    let title = base.join("Wii/title/00010000/52534245");
    fs::create_dir_all(&title).unwrap();

    let games = Dolphin::find_games(&base, None).unwrap();
    assert!(games.iter().any(|g| g.name == "RSBE"));
}

#[test]
fn dolphin_groups_gamecube_saves_by_game_code_and_names_the_group() {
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

    let mut titles = HashMap::new();
    titles.insert(
        "dolphin:gmse".to_string(),
        "Super Mario Sunshine".to_string(),
    );
    let config = Config {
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

#[test]
fn steam_find_steam_save_folders_keeps_every_user() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    fs::create_dir_all(base.join("userdata/111/730")).unwrap();
    fs::create_dir_all(base.join("userdata/222/730")).unwrap();

    let games = steam::find_steam_save_folders(&base, None).unwrap();
    let names: Vec<&str> = games.iter().map(|g| g.name.as_str()).collect();

    assert_eq!(games.len(), 2, "One entry per user and app: {names:?}");
    assert!(
        names.iter().any(|n| n.contains("user 111")),
        "The user id is part of the label: {names:?}"
    );
    assert!(
        names.iter().any(|n| n.contains("user 222")),
        "The user id is part of the label: {names:?}"
    );
}

/// Steam keeps folders of its own next to the games. They are not games.
#[test]
fn steam_leaves_out_its_own_folders() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    let userdata = base.join("userdata/12345");
    fs::create_dir_all(userdata.join("730")).unwrap();
    fs::create_dir_all(userdata.join("config")).unwrap();
    fs::create_dir_all(userdata.join("ugc")).unwrap();
    fs::create_dir_all(userdata.join("gamerecordings")).unwrap();

    let mut config = Config::default();
    config.backup.steam_mode = pandora_core::config::SteamMode::Saves;

    let games = Steam::find_games(&base, Some(&config)).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();

    assert!(names.contains(&"App 730 (Steam data)"));
    assert!(!names.iter().any(|n| n.contains("config")));
    assert!(!names.iter().any(|n| n.contains("ugc")));
    assert!(!names.iter().any(|n| n.contains("gamerecordings")));
}

/// The Proton runtimes are installed like games, and they are not games.
#[test]
fn steam_leaves_out_the_proton_runtimes() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("steam");
    let steamapps = base.join("steamapps");
    fs::create_dir_all(steamapps.join("compatdata/0/pfx")).unwrap();
    fs::create_dir_all(steamapps.join("compatdata/1493710/pfx")).unwrap();
    fs::create_dir_all(steamapps.join("compatdata/3658110/pfx")).unwrap();
    fs::create_dir_all(steamapps.join("compatdata/2222/pfx")).unwrap();

    for (app, name) in [
        ("1493710", "Proton Experimental"),
        ("3658110", "Proton 10.0"),
    ] {
        fs::write(
            steamapps.join(format!("appmanifest_{app}.acf")),
            format!("\"AppState\"\n{{\n\t\"appid\"\t\t\"{app}\"\n\t\"name\"\t\t\"{name}\"\n}}\n"),
        )
        .unwrap();
    }

    let mut config = Config::default();
    config.backup.steam_mode = pandora_core::config::SteamMode::Saves;

    let games = Steam::find_games(&base, Some(&config)).unwrap();
    let names: Vec<_> = games.iter().map(|g| g.name.as_str()).collect();

    assert!(
        names.contains(&"App 2222 (Wine prefix)"),
        "a real game keeps its prefix: {names:?}"
    );
    assert!(
        !names.iter().any(|n| n.contains("Proton")),
        "the Proton runtimes are not games: {names:?}"
    );
    assert!(
        !names.iter().any(|n| n.contains("App 0 ")),
        "the shared prefix is not a game: {names:?}"
    );
}

/// A bottle with a save folder in it, the way a Wine game keeps them.
fn bottle_with_saves(bottle: &std::path::Path, vendor: &str, game: &str) {
    let saves = bottle.join(format!(
        "drive_c/users/steamuser/AppData/LocalLow/{vendor}/{game}"
    ));
    fs::create_dir_all(&saves).unwrap();
    fs::write(saves.join("profile.dat"), "save").unwrap();
}

#[test]
fn bottles_finds_the_saves_inside_a_bottle() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("bottles");
    let bottle = base.join("versions/4.20/bottles/Escape from Tarkov");
    fs::create_dir_all(&bottle).unwrap();
    bottle_with_saves(&bottle, "Battlestate Games", "Escape from Tarkov");

    let games = Bottles::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Escape from Tarkov");
    assert!(
        games[0]
            .save_path
            .ends_with("LocalLow/Battlestate Games/Escape from Tarkov")
    );
}

#[test]
fn bottles_finds_the_older_layout_too() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("bottles");
    let bottle = base.join("bottles/Hades");
    fs::create_dir_all(&bottle).unwrap();
    bottle_with_saves(&bottle, "Supergiant Games", "Hades");

    let games = Bottles::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].name, "Hades");
}

#[test]
fn bottles_leaves_out_the_game_files() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("bottles");
    let bottle = base.join("bottles/Big Game");
    fs::create_dir_all(bottle.join("drive_c/Games/Big Game")).unwrap();

    assert!(Bottles::find_games(&base, None).unwrap().is_empty());
}

#[test]
fn bottles_finds_the_saves_of_several_bottles() {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().join("bottles");

    for name in ["Hades", "Celeste"] {
        let bottle = base.join(format!("versions/4.20/bottles/{name}"));
        fs::create_dir_all(&bottle).unwrap();
        bottle_with_saves(&bottle, "Supergiant Games", name);
    }

    let games = Bottles::find_games(&base, None).unwrap();
    assert_eq!(games.len(), 2);
}

#[test]
fn presence_reports_each_state() {
    use pandora_core::cli::Launcher;
    use pandora_core::config::{Config, EmulatorPaths};
    use pandora_core::launchers::Presence;

    let temp = tempfile::tempdir().unwrap();
    let config = Config {
        paths: EmulatorPaths {
            mame: Some(temp.path().to_path_buf()),
            ..Default::default()
        },
        ..Default::default()
    };

    assert!(matches!(
        Launcher::Mame.presence(Some(&config)),
        Presence::Broken { .. }
    ));

    assert_eq!(
        Launcher::Nestopia.presence(Some(&Config::default())),
        Presence::NeedsSetup
    );

    match Launcher::Cemu.presence(None) {
        Presence::NotFound { checked } => assert_ne!(checked.len(), 0),
        Presence::Found { .. } => {}
        other => panic!("unexpected state: {other:?}"),
    }
}
