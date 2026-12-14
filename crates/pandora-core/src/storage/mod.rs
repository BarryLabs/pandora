//! Opaque object storage for encrypted backups.
//!
//! This is the groundwork for the hosted-service roadmap: a backend stores
//! already-encrypted backup bytes as opaque objects, named by an [`ObjectId`],
//! without knowing anything about launchers, games, ZIP archives or save
//! files. [format.md](../../../docs/format.md) is the contract for the bytes
//! themselves, so any backend that can store and return them verbatim works —
//! a local directory now, a cloud bucket later.
//!
//! Nothing here encrypts or decrypts. Callers pass the bytes of a locked
//! backup (and, if they want integrity checks on the other machine, its
//! `.sha256` sidecar) as separate objects.

use crate::file::{replace_file, restrict};
use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The name of one opaque object in a backend.
///
/// Names are restricted to a flat, portable set of characters so every backend
/// can use them as a key without path traversal or case-sensitivity traps.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(String);

impl ObjectId {
    /// Check a name before using it as an object key.
    pub fn parse(text: &str) -> Result<Self> {
        let valid = !text.is_empty()
            && text.len() <= 128
            && !text.starts_with('.')
            && !text.contains("..")
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
        if !valid {
            bail!("'{text}' is not a valid storage object name");
        }
        Ok(Self(text.to_string()))
    }

    /// The name as a string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ObjectId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::str::FromStr for ObjectId {
    type Err = anyhow::Error;

    fn from_str(text: &str) -> Result<Self> {
        Self::parse(text)
    }
}

/// A place that stores opaque objects.
///
/// Objects are immutable once written: `put` replaces an object of the same
/// name atomically, and `get` returns exactly the bytes that were put in.
pub trait Backend {
    /// Store an object, replacing any existing one with the same name.
    fn put(&self, id: &ObjectId, bytes: &[u8]) -> Result<()>;

    /// Read an object back, or fail if it does not exist.
    fn get(&self, id: &ObjectId) -> Result<Vec<u8>>;

    /// Every object name currently stored.
    fn list(&self) -> Result<Vec<ObjectId>>;

    /// Remove an object. Fails if it does not exist.
    fn delete(&self, id: &ObjectId) -> Result<()>;
}

/// A private directory of opaque objects, one file per name.
///
/// This is the local implementation of [`Backend`]; remote providers can
/// implement the same trait without changing anything about the format.
pub struct LocalBackend {
    root: PathBuf,
}

impl LocalBackend {
    /// Open a directory, creating it if needed.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        crate::file::create_private_dir(&root)
            .with_context(|| format!("Failed to create object store {}...", root.display()))?;
        Ok(Self { root })
    }

    /// Where the store keeps its objects.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn path(&self, id: &ObjectId) -> PathBuf {
        self.root.join(id.as_str())
    }
}

impl Backend for LocalBackend {
    fn put(&self, id: &ObjectId, bytes: &[u8]) -> Result<()> {
        let path = self.path(id);
        let mut tmp = tempfile::NamedTempFile::new_in(&self.root)
            .with_context(|| format!("Failed to write object {id}..."))?;
        tmp.write_all(bytes)
            .with_context(|| format!("Failed to write object {id}..."))?;
        tmp.as_file()
            .sync_all()
            .with_context(|| format!("Failed to write object {id}..."))?;
        let tmp = tmp.into_temp_path();
        replace_file(&tmp, &path).with_context(|| format!("Failed to store object {id}..."))?;
        restrict(&path).with_context(|| format!("Failed to protect object {id}..."))?;
        Ok(())
    }

    fn get(&self, id: &ObjectId) -> Result<Vec<u8>> {
        let path = self.path(id);
        std::fs::read(&path).with_context(|| format!("Failed to read object {id}..."))
    }

    fn list(&self) -> Result<Vec<ObjectId>> {
        let mut ids = Vec::new();
        for entry in std::fs::read_dir(&self.root)
            .with_context(|| format!("Failed to list object store {}...", self.root.display()))?
        {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            if let Some(name) = entry.file_name().to_str()
                && let Ok(id) = ObjectId::parse(name)
            {
                ids.push(id);
            }
        }
        ids.sort();
        Ok(ids)
    }

    fn delete(&self, id: &ObjectId) -> Result<()> {
        std::fs::remove_file(self.path(id))
            .with_context(|| format!("Failed to delete object {id}..."))
    }
}

#[cfg(test)]
mod tests {
    use super::{Backend, LocalBackend, ObjectId};

    #[test]
    fn object_names_are_flat_and_portable() {
        assert!(ObjectId::parse("xemu-Xemu-20261227_061200.zip.enc").is_ok());
        for bad in ["", ".hidden", "../escape", "a/b", "a\\b", "a..b", "a:b"] {
            assert!(ObjectId::parse(bad).is_err(), "{bad} should be refused");
        }
    }

    #[test]
    fn objects_come_back_exactly_as_they_were_put() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let store = LocalBackend::open(dir.path().join("objects"))?;
        let a = ObjectId::parse("one.bin")?;
        let b = ObjectId::parse("two.bin")?;

        store.put(&a, b"\0PNDR\x01first")?;
        store.put(&b, b"second")?;
        assert_eq!(store.get(&a)?, b"\0PNDR\x01first");
        assert_eq!(store.list()?, vec![a.clone(), b.clone()]);

        store.put(&a, b"replaced")?;
        assert_eq!(store.get(&a)?, b"replaced");

        store.delete(&a)?;
        assert_eq!(store.list()?, vec![b]);
        assert!(store.get(&a).is_err());
        assert!(store.delete(&a).is_err());
        Ok(())
    }
}
