//! Naming games, so a save is called after its game instead of its ID.
//!
//! The names live in `titles.toml` beside the settings file, which is where
//! the engine looks for them. A name can be given to one launcher, or to a
//! family of launchers that read the same IDs, such as every Switch emulator.

use crate::args::{OutputFormat, TitlesAction};
use anyhow::{Context, Result, bail};
use pandora_core::cli::Launcher;
use pandora_core::titledb::{self, TitleDb};
use std::path::{Path, PathBuf};

/// The name database that belongs to a settings file.
#[must_use]
pub fn path(settings: &Path) -> PathBuf {
    let dir = settings.parent().unwrap_or_else(|| Path::new(""));
    let toml_path = dir.join("titles.toml");
    let json_path = dir.join("titles.json");

    if !toml_path.is_file() && json_path.is_file() {
        json_path
    } else {
        toml_path
    }
}

/// Run a `pandora titles` command.
pub fn run(settings: &Path, action: &TitlesAction) -> Result<()> {
    let path = path(settings);

    match action {
        TitlesAction::List { format } => list(&path, *format),
        TitlesAction::Set { key, name } => set(&path, key, name),
        TitlesAction::Unset { key } => unset(&path, key),
        TitlesAction::Import {
            file,
            launcher,
            overwrite,
        } => import(
            &path,
            file,
            launcher.map_or("switch", Launcher::slug),
            *overwrite,
        ),
    }
}

/// Show every name that is known.
fn list(path: &Path, format: OutputFormat) -> Result<()> {
    let db = load(path)?;

    match format {
        OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&db)?),
        OutputFormat::Text => {
            if db.titles.is_empty() {
                println!(
                    "No names yet. Name a game with `pandora titles set {} \"Its Name\"`",
                    example_key()
                );
                return Ok(());
            }

            let mut keys: Vec<&String> = db.titles.keys().collect();
            keys.sort();

            let width = keys.iter().map(|key| key.len()).max().unwrap_or(0);
            for key in keys {
                println!("{key:<width$}  {}", db.titles[key]);
            }
        }
    }

    Ok(())
}

/// Name one ID.
fn set(path: &Path, key: &str, name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() {
        bail!("A game needs a name...");
    }

    let (owner, id) = split(key)?;
    let mut db = load(path)?;
    db.set(owner, id, name);
    db.save(path)?;

    println!("Named {owner}:{id} \"{name}\" in {}", path.display());
    Ok(())
}

/// Forget one name.
fn unset(path: &Path, key: &str) -> Result<()> {
    let (owner, id) = split(key)?;
    let mut db = load(path)?;

    if db.remove(owner, id) {
        db.save(path)?;
        println!("Forgot the name of {owner}:{id} in {}", path.display());
    } else {
        println!("{owner}:{id} has no name.");
    }

    Ok(())
}

/// Read the names out of another program's title database.
fn import(path: &Path, file: &Path, owner: &str, overwrite: bool) -> Result<()> {
    let mut db = load(path)?;
    let imported = db.import(file, owner, overwrite)?;

    if imported.total() == 0 {
        println!("No game in {} had both an ID and a name.", file.display());
        return Ok(());
    }

    db.save(path)?;

    let mut parts = vec![format!("{} added", imported.added)];
    if imported.replaced > 0 {
        parts.push(format!("{} replaced", imported.replaced));
    }
    if imported.kept > 0 {
        parts.push(format!("{} left as they were", imported.kept));
    }
    if imported.skipped > 0 {
        parts.push(format!("{} without an ID or a name", imported.skipped));
    }

    println!(
        "Read {} entries from {} into {}: {}",
        imported.total(),
        file.display(),
        path.display(),
        parts.join(", ")
    );

    Ok(())
}

/// Read the database, treating a missing file as no names yet.
fn load(path: &Path) -> Result<TitleDb> {
    TitleDb::load(path).with_context(|| format!("Could not read the names in {}", path.display()))
}

/// Split `eden:0400486024DEC000`, or `switch:0400486024DEC000`, into the thing
/// the name is for and the ID it names.
fn split(key: &str) -> Result<(&'static str, &str)> {
    let key = key.trim();
    let Some((owner, id)) = key.split_once(':') else {
        bail!(
            "'{key}' needs a launcher and an ID, like `{}`",
            example_key()
        );
    };

    let (owner, id) = (owner.trim(), id.trim());
    if id.is_empty() {
        bail!("'{key}' has no ID after the colon...");
    }

    let owner = if let Ok(launcher) = owner.parse::<Launcher>() {
        launcher.slug()
    } else if let Some(family) = titledb::families()
        .iter()
        .find(|family| family.eq_ignore_ascii_case(owner))
    {
        family
    } else {
        let families = titledb::families().join(", ");
        bail!("'{owner}' is not a launcher, or a family such as {families}...");
    };

    Ok((owner, id))
}

/// An example key for the messages, using a Switch title ID because those are
/// the IDs that need a name to be readable.
fn example_key() -> String {
    titledb::key_in("switch", "0400486024DEC000")
}

#[cfg(test)]
mod tests {
    use super::{path, split};
    use std::path::Path;
    use std::path::PathBuf;

    #[test]
    fn a_launcher_and_an_id_are_read() {
        assert_eq!(
            split("eden:0400486024DEC000").unwrap(),
            ("eden", "0400486024DEC000")
        );
        assert_eq!(split("Eden:0400").unwrap(), ("eden", "0400"));
    }

    #[test]
    fn a_family_of_launchers_is_read_too() {
        assert_eq!(split("switch:0400").unwrap(), ("switch", "0400"));
        assert_eq!(split("SWITCH:0400").unwrap(), ("switch", "0400"));
    }

    #[test]
    fn a_key_without_an_id_or_a_known_owner_is_refused() {
        assert!(split("0400486024DEC000").is_err());
        assert!(split("eden:").is_err());
        assert!(split("playstation:0400").is_err());

        let error = split("playstation:0400").unwrap_err().to_string();
        assert!(
            error.contains("switch"),
            "the error names a family: {error}"
        );
    }

    #[test]
    fn a_database_already_there_is_written_back_where_it_is() {
        let temp = tempfile::tempdir().unwrap();
        let settings = temp.path().join("config.toml");
        std::fs::write(&settings, "").unwrap();

        assert_eq!(path(&settings), temp.path().join("titles.toml"));

        std::fs::write(temp.path().join("titles.json"), "{}").unwrap();
        assert_eq!(path(&settings), temp.path().join("titles.json"));

        std::fs::write(temp.path().join("titles.toml"), "").unwrap();
        assert_eq!(
            path(&settings),
            temp.path().join("titles.toml"),
            "the format the engine reads first wins"
        );

        assert_eq!(path(Path::new("config.toml")), PathBuf::from("titles.toml"));
    }
}
