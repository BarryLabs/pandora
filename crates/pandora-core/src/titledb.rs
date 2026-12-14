//! An optional file that gives games readable names instead of IDs.

use crate::cli::Launcher;
use anyhow::{Context, Result, bail};
use serde::de::{DeserializeSeed, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// The largest title database Pandora will read. A database of every Switch
/// title is tens of megabytes, so this is well above one, and low enough that
/// a file cannot be made to fill memory.
const MAX_DB_SIZE: u64 = 512 * 1024 * 1024;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TitleDb {
    /// Names keyed by `<launcher>:<id>`, for example `"steam:1234560"`.
    pub titles: HashMap<String, String>,
}

impl TitleDb {
    /// The name listed for a launcher's ID, if there is one.
    ///
    /// A name given to the launcher's family is used when the launcher has
    /// none of its own, so one entry can name a game everywhere it is played.
    #[must_use]
    pub fn name(&self, launcher: Launcher, id: &str) -> Option<&str> {
        let listed = |key: String| self.titles.get(&key).map(String::as_str);

        listed(key(launcher, id))
            .or_else(|| family(launcher).and_then(|family| listed(key_in(family, id))))
    }

    /// Name an ID.
    ///
    /// `owner` is a launcher's name, or the name of a family of launchers.
    pub fn set(&mut self, owner: &str, id: &str, name: &str) {
        self.titles.insert(key_in(owner, id), name.to_string());
    }

    /// Forget the name of an ID. True when there was one.
    pub fn remove(&mut self, owner: &str, id: &str) -> bool {
        self.titles.remove(&key_in(owner, id)).is_some()
    }

    /// Write the names to a file, replacing the one that was there.
    ///
    /// The format is taken from the file's extension, so a database that was
    /// read as JSON is written back as JSON. The file is only replaced once
    /// the new one is complete, and is kept private, so a name is never
    /// half-written and never readable by others.
    pub fn save(&self, path: &Path) -> Result<()> {
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("toml");
        let context = || format!("Failed to write the title names to {}...", path.display());

        let text = if extension == "json" {
            serde_json::to_string_pretty(self).with_context(context)?
        } else {
            let mut titles = toml::Table::new();
            for (key, name) in &self.titles {
                titles.insert(key.clone(), toml::Value::String(name.clone()));
            }

            let mut root = toml::Table::new();
            root.insert("titles".to_string(), toml::Value::Table(titles));
            toml::to_string_pretty(&root).with_context(context)?
        };

        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create {}...", parent.display()))?;
        }

        let tmp = path.with_extension(format!("{extension}.tmp"));
        let mut file = crate::file::create_private_file(&tmp)
            .with_context(|| format!("Failed to write {}...", tmp.display()))?;
        std::io::Write::write_all(&mut file, text.as_bytes())
            .with_context(|| format!("Failed to write {}...", tmp.display()))?;
        file.sync_all()
            .with_context(|| format!("Failed to write {}...", tmp.display()))?;
        crate::file::replace_file(&tmp, path)
            .with_context(|| format!("Failed to replace {}...", path.display()))?;
        crate::file::restrict(path)
            .with_context(|| format!("Failed to protect {}...", path.display()))?;

        Ok(())
    }

    /// Load a database from a `.json` or `.toml` file.
    pub fn load(path: &Path) -> Result<Self> {
        if !path.is_file() {
            return Ok(Self::default());
        }

        let metadata = std::fs::metadata(path)
            .with_context(|| format!("Failed to read title database: {}...", path.display()))?;
        if metadata.len() > MAX_DB_SIZE {
            bail!(
                "{} is larger than the {MAX_DB_SIZE} bytes of a title database Pandora reads...",
                path.display()
            );
        }

        let text = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read title database: {}...", path.display()))?;
        let context = || format!("Failed to parse title database: {}...", path.display());

        let is_json = path.extension().and_then(|e| e.to_str()) == Some("json");
        let db = if is_json {
            serde_json::from_str(&text).with_context(context)?
        } else {
            toml::from_str(&text).with_context(context)?
        };
        Ok(db)
    }
}

/// What an import changed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Imported {
    /// Names that were added.
    pub added: usize,
    /// Names that replaced one that was already set.
    pub replaced: usize,
    /// Names that were left alone because the ID already had one.
    pub kept: usize,
    /// Entries that had no ID or no name, and could not be used.
    pub skipped: usize,
}

impl Imported {
    /// Every entry the file held, used or not.
    #[must_use]
    pub const fn total(&self) -> usize {
        self.added + self.replaced + self.kept + self.skipped
    }
}

impl TitleDb {
    /// Read the names from another program's title database into this one.
    ///
    /// Two kinds of file are read:
    ///
    /// - A title database written by another program, such as the
    ///   `titles.json` of the Switch title database: an object of numbers,
    ///   each holding an `id` and a `name`. Every name is given to `owner`.
    /// - A file in Pandora's own shape, whose `titles` table is added as it
    ///   is, keeping the launchers its keys name.
    ///
    /// The file is read once, entry by entry, so its size does not decide how
    /// much memory is needed. A name that is already set is kept unless
    /// `overwrite` is true.
    pub fn import(&mut self, path: &Path, owner: &str, overwrite: bool) -> Result<Imported> {
        let metadata = std::fs::metadata(path)
            .with_context(|| format!("Failed to read {}...", path.display()))?;

        if !metadata.is_file() {
            bail!("{} is not a file...", path.display());
        }
        if path.extension().and_then(|e| e.to_str()) == Some("toml") {
            bail!(
                "{} is one of Pandora's own files. Put it next to the settings file to use it...",
                path.display()
            );
        }
        if metadata.len() > MAX_DB_SIZE {
            bail!(
                "{} is larger than the {MAX_DB_SIZE} bytes of a title database Pandora reads...",
                path.display()
            );
        }

        let reader = std::io::BufReader::new(
            std::fs::File::open(path)
                .with_context(|| format!("Failed to read {}...", path.display()))?,
        );

        let seed = Seed {
            db: self,
            owner,
            overwrite,
            imported: Imported::default(),
            path,
            mode: Mode::Look,
        };

        let mut deserializer = serde_json::Deserializer::from_reader(reader);
        let imported = seed
            .deserialize(&mut deserializer)
            .with_context(|| format!("Failed to read the names in {}...", path.display()))?;

        Ok(imported)
    }
}

/// Whether the file being read is another program's, or Pandora's own.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Nothing has said which one it is yet.
    Look,
    /// A title database of `id` and `name`, keyed by numbers.
    Foreign,
    /// A file in Pandora's own shape.
    Ours,
}

/// One entry of another program's title database.
#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: Option<String>,
}

/// Reads the top level of a title database, one entry at a time.
struct Seed<'a> {
    db: &'a mut TitleDb,
    owner: &'a str,
    overwrite: bool,
    imported: Imported,
    path: &'a Path,
    mode: Mode,
}

impl<'de> DeserializeSeed<'de> for Seed<'_> {
    type Value = Imported;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for Seed<'_> {
    type Value = Imported;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a title database")
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut map: A) -> Result<Self::Value, A::Error> {
        while let Some(key) = map.next_key::<String>()? {
            if key.eq_ignore_ascii_case("titles") {
                self.mode = Mode::Ours;
                let mut names = OursSeed {
                    db: self.db,
                    imported: &mut self.imported,
                    overwrite: self.overwrite,
                };
                map.next_value_seed(&mut names)?;
                continue;
            }

            if self.mode == Mode::Ours {
                return Err(serde::de::Error::custom(format!(
                    "`{}` holds Pandora's own names as well as another program's...",
                    self.path.display()
                )));
            }
            self.mode = Mode::Foreign;

            let entry: Entry = map.next_value()?;
            match (entry.id, entry.name) {
                (Some(id), Some(name)) if !name.trim().is_empty() => {
                    let key = key_in(self.owner, &id);
                    keep_or_set(
                        self.db,
                        &mut self.imported,
                        self.overwrite,
                        &key,
                        name.trim(),
                    );
                }
                _ => self.imported.skipped += 1,
            }
        }

        if self.mode == Mode::Look {
            return Err(serde::de::Error::custom(format!(
                "`{}` holds no names...",
                self.path.display()
            )));
        }

        Ok(self.imported)
    }
}

/// Reads Pandora's own `titles` map one entry at a time.
struct OursSeed<'a> {
    db: &'a mut TitleDb,
    imported: &'a mut Imported,
    overwrite: bool,
}

impl<'de> DeserializeSeed<'de> for &mut OursSeed<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for &mut OursSeed<'_> {
    type Value = ();

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("Pandora's titles map")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        while let Some(key) = map.next_key::<String>()? {
            let name = map.next_value::<String>()?;
            keep_or_set(self.db, self.imported, self.overwrite, &key, &name);
        }
        Ok(())
    }
}

/// Add a name, or replace one that is there when the import says so.
fn keep_or_set(db: &mut TitleDb, imported: &mut Imported, overwrite: bool, key: &str, name: &str) {
    match db.titles.get(key) {
        Some(existing) if existing == name || !overwrite => {
            imported.kept += 1;
        }
        Some(_) => {
            db.titles.insert(key.to_string(), name.to_string());
            imported.replaced += 1;
        }
        None => {
            db.titles.insert(key.to_string(), name.to_string());
            imported.added += 1;
        }
    }
}

/// The key a launcher's ID is stored under.
#[must_use]
pub fn key(launcher: Launcher, id: &str) -> String {
    key_in(launcher.slug(), id)
}

/// The key an ID is stored under, for a launcher or a family of launchers.
#[must_use]
pub fn key_in(owner: &str, id: &str) -> String {
    format!("{}:{}", owner, id.to_lowercase())
}

/// The family of launchers a launcher belongs to, if the members of that
/// family read the same IDs.
///
/// The Switch emulators in the Yuzu family all read the same title IDs, so a
/// name given to `switch` names the game in every one of them.
#[must_use]
pub fn family(launcher: Launcher) -> Option<&'static str> {
    matches!(
        launcher,
        Launcher::Yuzu | Launcher::Citron | Launcher::Torzu | Launcher::Eden
    )
    .then_some("switch")
}

/// Every family a name can be given to, as well as a launcher.
#[must_use]
pub const fn families() -> &'static [&'static str] {
    &["switch"]
}

/// The name for a launcher's ID, or the ID itself when there is no name.
#[must_use]
pub fn resolve_name(db: Option<&TitleDb>, launcher: Launcher, raw: &str) -> String {
    db.and_then(|db| db.name(launcher, raw))
        .unwrap_or(raw)
        .to_string()
}

/// Load a title database.
pub fn load(path: &Path) -> Result<TitleDb> {
    TitleDb::load(path)
}
