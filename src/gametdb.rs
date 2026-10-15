//! Game titles from GameTDB's `wiitdb.xml` (GameCube and Wii).
//!
//! Pandora does not ship this file. Download it from <https://www.gametdb.com/wiitdb.zip>,
//! unzip `wiitdb.xml`, and place it next to `config.toml`.

use anyhow::{Context, Result};
use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = "wiitdb.xml";

pub fn default_path() -> Option<PathBuf> {
    crate::config::Config::path()
        .ok()
        .and_then(|p| p.parent().map(|dir| dir.join(FILE_NAME)))
}

pub fn load(path: &Path) -> Result<HashMap<String, String>> {
    if !path.is_file() {
        return Ok(HashMap::new());
    }
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read {}...", path.display()))?;
    parse(&text).with_context(|| format!("Failed to parse {}...", path.display()))
}

#[derive(Default)]
struct Game {
    id: Option<String>,
    english_title: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Reading {
    Nothing,
    Id,
    Title,
}

fn parse(xml: &str) -> Result<HashMap<String, String>> {
    let mut reader = Reader::from_str(xml);
    let mut base = HashMap::new();
    let mut other = HashMap::new();

    let mut game: Option<Game> = None;
    let mut english = false;
    let mut reading = Reading::Nothing;
    // The escaped text of the element being read. Entities such as `&amp;` arrive as
    // separate events, so the pieces are joined here and decoded once at the end.
    let mut raw = String::new();

    loop {
        match reader.read_event()? {
            Event::Start(e) => match e.name().as_ref() {
                "game" => game = Some(Game::default()),
                "id" => {
                    reading = Reading::Id;
                    raw.clear();
                }
                "locale" => english = is_english(&e),
                "title" if english => {
                    reading = Reading::Title;
                    raw.clear();
                }
                _ => {}
            },
            Event::Text(t) if reading != Reading::Nothing => {
                raw.push_str(&t.xml_content(XmlVersion::Implicit1_0));
            }
            Event::GeneralRef(r) if reading != Reading::Nothing => {
                raw.push('&');
                raw.push_str(&r.xml_content(XmlVersion::Implicit1_0));
                raw.push(';');
            }
            Event::End(e) => match e.name().as_ref() {
                "id" if reading == Reading::Id => {
                    if let Some(game) = game.as_mut() {
                        game.id = Some(unescape(&raw)?.trim().to_uppercase());
                    }
                    reading = Reading::Nothing;
                }
                "title" if reading == Reading::Title => {
                    if let Some(game) = game.as_mut()
                        && game.english_title.is_none()
                    {
                        game.english_title = Some(unescape(&raw)?.trim().to_string());
                    }
                    reading = Reading::Nothing;
                }
                "game" => {
                    if let Some(finished) = game.take() {
                        record(finished, &mut base, &mut other);
                    }
                }
                "locale" => english = false,
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }

    for (code, title) in other {
        base.entry(code).or_insert(title);
    }
    Ok(base)
}

fn is_english(start: &quick_xml::events::BytesStart) -> bool {
    start
        .attributes()
        .flatten()
        .any(|a| a.key.as_ref() == "lang" && a.value.as_ref() == "EN")
}

fn unescape(text: &str) -> Result<String> {
    Ok(quick_xml::escape::unescape(text)?.into_owned())
}

fn record(game: Game, base: &mut HashMap<String, String>, other: &mut HashMap<String, String>) {
    let (Some(id), Some(title)) = (game.id, game.english_title) else {
        return;
    };
    let code: String = id.chars().take(4).collect();
    if id.ends_with("01") {
        base.entry(code).or_insert(title);
    } else {
        other.entry(code).or_insert(title);
    }
}
