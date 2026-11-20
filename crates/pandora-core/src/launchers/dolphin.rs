use crate::Game;
use crate::config::{Config, EmulatorPaths};
use crate::gametdb;
use crate::launchers::{Emulator, name_has_extension, path_has_extension};
use anyhow::Result;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

pub struct Dolphin;

impl Emulator for Dolphin {
    const NAME: &'static str = "Dolphin";
    const ENV_VAR: &'static str = "DOLPHIN_PATH";

    fn config_path(paths: &EmulatorPaths) -> Option<&PathBuf> {
        paths.dolphin.as_ref()
    }

    fn candidate_paths() -> Vec<PathBuf> {
        #[cfg(target_os = "linux")]
        let candidates = [
            dirs::data_dir().map(|d| d.join("dolphin-emu")),
            dirs::home_dir().map(|h| h.join(".local/share/dolphin-emu")),
            dirs::home_dir()
                .map(|h| h.join(".var/app/org.DolphinEmu.dolphin-emu/data/dolphin-emu")),
        ];

        #[cfg(target_os = "windows")]
        let candidates = {
            let mut c = vec![
                dirs::document_dir().map(|d| d.join("Dolphin Emulator")),
                dirs::data_dir().map(|d| d.join("dolphin-emu")),
            ];
            for drive in 'D'..='Z' {
                c.push(Some(PathBuf::from(format!("{}:\\Dolphin Emulator", drive))));
            }
            c
        };

        // UNTESTED: written without access to a Mac. Verify before relying on it.
        #[cfg(target_os = "macos")]
        let candidates = [dirs::home_dir().map(|h| h.join("Library/Application Support/Dolphin"))];

        #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
        let candidates: [Option<PathBuf>; 0] = [];

        candidates.into_iter().flatten().collect()
    }

    fn validate(path: &Path) -> bool {
        path.join("GC").exists() || path.join("Wii").exists()
    }

    fn find_games(base: &Path, config: Option<&Config>) -> Result<Vec<Game>> {
        // Only read the title database when there are GameCube or Wii saves to name.
        let names = if base.join("GC").is_dir() || base.join("Wii/title").is_dir() {
            dolphin_names(config)?
        } else {
            HashMap::new()
        };
        let mut found = Vec::new();

        collect_gc_saves(base, &names, &mut found)?;
        collect_wii_titles(base, &names, &mut found)?;
        collect_gba_saves(base, &mut found)?;

        Ok(name_entries(&found))
    }
}

/// One entry, before it gets its final name.
struct Found {
    /// The game title, or its game code when no title is known.
    title: String,
    /// Where it is stored, used to tell apart entries with the same name.
    location: String,
    /// The folder the entry lives in.
    path: PathBuf,
    /// For a `GameCube` game, the save files that belong to it.
    files: Option<Vec<String>>,
}

/// Name the entries after their title, adding the location when names clash.
fn name_entries(found: &[Found]) -> Vec<Game> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for entry in found {
        *counts.entry(entry.title.as_str()).or_insert(0) += 1;
    }

    let mut games: Vec<Game> = found
        .iter()
        .map(|entry| {
            let name = if counts.get(entry.title.as_str()).copied().unwrap_or(0) > 1 {
                let location = if entry.location.is_empty() {
                    entry
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default()
                } else {
                    entry.location.clone()
                };
                format!("{} [{}]", entry.title, location)
            } else {
                entry.title.clone()
            };
            Game {
                name,
                save_path: entry.path.clone(),
                files: entry.files.clone(),
            }
        })
        .collect();
    games.sort_by_key(|g| g.name.to_lowercase());
    games
}

/// The best name for a game code.
fn game_label(code: &str, names: &HashMap<String, String>) -> String {
    names
        .get(&code.to_uppercase())
        .cloned()
        .unwrap_or_else(|| code.to_string())
}

/// Names for game codes. `titles.toml` wins over `GameTDB`.
fn dolphin_names(config: Option<&Config>) -> Result<HashMap<String, String>> {
    let mut names = match gametdb::default_path() {
        Some(path) => gametdb::load(&path)?,
        None => HashMap::new(),
    };
    if let Some(db) = config.and_then(|c| c.title_db.as_ref()) {
        for (key, title) in &db.titles {
            if let Some(code) = key.strip_prefix("dolphin:") {
                names.insert(code.to_uppercase(), title.clone());
            }
        }
    }
    Ok(names)
}

/// `GameCube` saves. Each `.gci` file holds a game code in its name.
///
/// The saves for one game on one card become a single entry, so other games on
/// the card are left alone.
fn collect_gc_saves(
    base: &Path,
    names: &HashMap<String, String>,
    out: &mut Vec<Found>,
) -> Result<()> {
    let gc = base.join("GC");
    if !gc.is_dir() {
        return Ok(());
    }

    for entry in std::fs::read_dir(&gc)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();

        if name.starts_with("Card ") {
            // A card folder directly under GC/.
            collect_gci_files(&entry.path(), &name, names, out)?;
        } else {
            // A region folder, such as GC/USA, holding card folders.
            for card in std::fs::read_dir(entry.path())? {
                let card = card?;
                let card_name = card.file_name().to_string_lossy().to_string();
                if card.file_type()?.is_dir() && card_name.starts_with("Card ") {
                    let label = format!("{name} {card_name}");
                    collect_gci_files(&card.path(), &label, names, out)?;
                }
            }
        }
    }
    Ok(())
}

/// Group the `.gci` files in one card folder by game code.
fn collect_gci_files(
    card: &Path,
    card_label: &str,
    names: &HashMap<String, String>,
    out: &mut Vec<Found>,
) -> Result<()> {
    // Keyed by game code. A file with no readable code gets its own entry.
    let mut groups: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();

    for file in std::fs::read_dir(card)? {
        let file = file?;
        let path = file.path();
        if !file.file_type()?.is_file() || !path_has_extension(&path, "gci") {
            continue;
        }
        let file_name = file.file_name().to_string_lossy().to_string();
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        let parts: Vec<&str> = stem.splitn(3, '-').collect();
        let (key, title) = match parts.as_slice() {
            [_maker, code, _save] if code.len() == 4 => {
                ((*code).to_string(), game_label(code, names))
            }
            _ => (format!("file:{file_name}"), stem.clone()),
        };

        groups
            .entry(key)
            .or_insert_with(|| (title, Vec::new()))
            .1
            .push(file_name);
    }

    for (_, (title, mut files)) in groups {
        files.sort();
        out.push(Found {
            title,
            location: card_label.to_string(),
            path: card.to_path_buf(),
            files: Some(files),
        });
    }
    Ok(())
}

/// Wii saves. Each title folder is named after its game code in hex, for example
/// `52534245` for `RSBE`.
fn collect_wii_titles(
    base: &Path,
    names: &HashMap<String, String>,
    out: &mut Vec<Found>,
) -> Result<()> {
    let wii = base.join("Wii/title");
    if !wii.is_dir() {
        return Ok(());
    }

    for high in std::fs::read_dir(&wii)? {
        let high = high?;
        if !high.file_type()?.is_dir() {
            continue;
        }
        for low in std::fs::read_dir(high.path())? {
            let low = low?;
            if !low.file_type()?.is_dir() {
                continue;
            }
            let low_name = low.file_name().to_string_lossy().to_string();
            let title = wii_game_code(&low_name)
                .map_or_else(|| low_name.clone(), |code| game_label(&code, names));
            out.push(Found {
                title,
                location: low_name,
                path: low.path(),
                files: None,
            });
        }
    }
    Ok(())
}

/// Decode a Wii title folder name (hex of four ASCII characters) into its game code.
fn wii_game_code(folder: &str) -> Option<String> {
    if folder.len() != 8 {
        return None;
    }
    let bytes: Vec<u8> = (0..8)
        .step_by(2)
        .map(|i| u8::from_str_radix(&folder[i..i + 2], 16).ok())
        .collect::<Option<_>>()?;
    if bytes.iter().all(u8::is_ascii_alphanumeric) {
        String::from_utf8(bytes).ok()
    } else {
        None
    }
}

/// Game Boy Advance saves, one file per ROM.
fn collect_gba_saves(base: &Path, out: &mut Vec<Found>) -> Result<()> {
    let gba = base.join("GBA");
    if !gba.is_dir() {
        return Ok(());
    }
    let gba_saves = if gba.join("Saves").exists() {
        gba.join("Saves")
    } else {
        gba
    };

    for entry in std::fs::read_dir(&gba_saves)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name_has_extension(&name, "sav") || name_has_extension(&name, "srm") {
            let stem = name.split('.').next().unwrap_or(&name).to_string();
            out.push(Found {
                title: format!("GBA_{stem}"),
                location: String::new(),
                path: entry.path(),
                files: None,
            });
        }
    }
    Ok(())
}
