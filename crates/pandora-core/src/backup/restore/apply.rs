//! Writing restored files into place, without ever leaving a save half written.

use super::{
    ChecksumStatus, Config, Context, Game, Local, Path, PathBuf, Result, Zeroizing, bail,
    checksum_status, crypto, fs, is_encrypted_path, is_within_home, location, manifest,
    stage_files, unique_archive_path, unzip_file, zip_dir_with_settings,
};

/// Restore only the files in the archive, leaving the rest of `target` alone.
/// An archive that is ready to be restored.
pub(super) struct Prepared {
    /// The archive to read from. For a locked backup, a decrypted copy.
    pub(super) zip: PathBuf,
    /// How the archive checked out.
    pub(super) checksum: ChecksumStatus,
    /// Holds the decrypted copy's folder. Dropping it deletes the folder.
    _temp: Option<tempfile::TempDir>,
}

pub(super) fn restore_selected_files(
    config: &Config,
    target: &Path,
    zip_path: &Path,
    backup_dir: &Path,
    wanted: Option<&[String]>,
) -> Result<()> {
    fs::create_dir_all(target)
        .with_context(|| format!("Failed to create directory: {}...", target.display()))?;
    let parent = target
        .parent()
        .context("Invalid save path: no parent directory...")?;

    // Staged beside the target, so the moves stay on one filesystem.
    let staging = tempfile::Builder::new()
        .prefix(".pandora-restore-")
        .tempdir_in(parent)
        .context("Failed to create staging directory...")?;
    let staged = staging.path().join("new");
    unzip_file(zip_path, &staged)
        .context("Failed to extract backup. Live saves were not modified...")?;

    let names: Vec<String> = fs::read_dir(&staged)?
        .filter_map(std::result::Result::ok)
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|name| wanted.is_none_or(|wanted| wanted.iter().any(|w| w == name)))
        .collect();
    if names.is_empty() {
        bail!("Backup contains no save files...");
    }

    // Keep a copy of the files this restore replaces.
    if config.backup.pre_restore_backup {
        let existing: Vec<String> = names
            .iter()
            .filter(|n| target.join(n).is_file())
            .cloned()
            .collect();
        if !existing.is_empty() {
            let timestamp = Local::now().format("%Y%m%d_%H%M%S");
            let mut safety_path =
                unique_archive_path(backup_dir, &format!("auto_pre_restore_{timestamp}"), ".zip")?;
            let snapshot = stage_files(target, &existing)?;
            zip_dir_with_settings(snapshot.path(), safety_path.path(), &config.backup)?;
            safety_path.commit();
        }
    }

    // Move each file into place. A replaced file is moved aside first, so it
    // can be put back if a later file fails.
    let aside = staging.path().join("old");
    fs::create_dir_all(&aside)?;
    let mut replaced: Vec<String> = Vec::new();
    let mut placed: Vec<String> = Vec::new();
    let mut outcome: Result<()> = Ok(());
    for name in &names {
        if let Err(e) = place_file(target, &staged, &aside, name, &mut replaced, &mut placed) {
            outcome = Err(e);
            break;
        }
    }

    if let Err(e) = outcome {
        for name in &placed {
            let _ = fs::remove_file(target.join(name));
        }
        for name in &replaced {
            if let Err(rollback) = fs::rename(aside.join(name), target.join(name)) {
                // Keep the staging folder so the previous files are not deleted.
                let kept = staging.keep();
                bail!(
                    "Restore failed ({}) and rollback failed ({}). Previous files are preserved in {}...",
                    e,
                    rollback,
                    kept.display()
                );
            }
        }
        return Err(e).context("Failed to restore save files. The previous files were put back...");
    }

    Ok(())
}

/// Move one restored file into place, moving aside the file it replaces.
pub(super) fn place_file(
    target: &Path,
    staged: &Path,
    aside: &Path,
    name: &str,
    replaced: &mut Vec<String>,
    placed: &mut Vec<String>,
) -> Result<()> {
    let dest = target.join(name);
    if dest.exists() {
        fs::rename(&dest, aside.join(name))
            .with_context(|| format!("Failed to move aside {}...", dest.display()))?;
        replaced.push(name.to_string());
    }
    fs::rename(staged.join(name), &dest).with_context(|| {
        format!(
            "Failed to move restored file into place: {}...",
            dest.display()
        )
    })?;
    placed.push(name.to_string());
    Ok(())
}

/// Where a restore should put the saves.
///
/// The place the caller asked for wins. Otherwise it is where the game keeps
/// its saves, which the manifest knows even when the game is not installed.
pub(super) fn restore_target(
    found: Option<&Game>,
    manifest: Option<&manifest::Manifest>,
    target: Option<&Path>,
) -> Result<PathBuf> {
    if let Some(target) = target {
        return Ok(target.to_path_buf());
    }
    if let Some(game) = found {
        return Ok(game.save_path.clone());
    }

    // The game is not installed here, so the destination comes from the
    // archive itself. The archive is not trusted to choose where it lands, so
    // the destination must be inside the home folder unless the caller has
    // given one explicitly.
    let manifest = manifest.context(
        "The game was not found, and this backup has no manifest to say where its saves go...",
    )?;
    let destination = manifest_destination(manifest);
    if !is_within_home(&destination) {
        bail!(
            "This backup wants its saves put at {}, which is outside your home folder. \
             Pick the folder with --to if that is where you want them...",
            destination.display()
        );
    }
    Ok(destination)
}

/// Where a manifest says the saves go, on this machine.
///
/// The anchored location is used first, because it is resolved here and so is
/// right for this machine. The absolute path is only the fallback for manifests
/// that predate anchors, or for a location no anchor covers.
pub(in crate::backup) fn manifest_destination(manifest: &manifest::Manifest) -> PathBuf {
    manifest
        .location
        .as_ref()
        .and_then(location::Location::resolve)
        .unwrap_or_else(|| manifest.save_path.clone())
}

/// Check an archive and unlock it when needed.
pub(super) fn prepare_archive(
    config: &Config,
    backup_file: &Path,
    decrypt: bool,
    password: Option<&str>,
) -> Result<Prepared> {
    let is_encrypted = is_encrypted_path(backup_file);

    if decrypt && !is_encrypted {
        bail!(
            "Backup {} is not encrypted. Drop the decrypt flag to restore it...",
            backup_file.display()
        );
    }

    let checksum = checksum_status(backup_file)?;
    if checksum == ChecksumStatus::Mismatch {
        return Err(crate::error::Corrupt(format!(
            "Backup checksum verification failed for {}. The archive may be corrupted...",
            backup_file.display()
        ))
        .into());
    }

    if is_encrypted {
        let pass = match password {
            Some(p) => Zeroizing::new(p.to_string()),
            None => crypto::get_password().context("Failed to get decryption password...")?,
        };
        // The decrypted archive lives in its own folder, so it is cleaned up
        // when the restore finishes.
        let temp = tempfile::tempdir()?;
        let temp_path = temp.path().join("backup.zip");
        crypto::decrypt_file(backup_file, &temp_path, &pass, &config.encryption)
            .context("Decryption failed - wrong password or corrupted file...")?;
        return Ok(Prepared {
            zip: temp_path,
            checksum,
            _temp: Some(temp),
        });
    }

    Ok(Prepared {
        zip: backup_file.to_path_buf(),
        checksum,
        _temp: None,
    })
}

/// The name of the one file in an archive.
pub(super) fn staged_file_name(zip_path: &Path) -> Result<String> {
    let file = fs::File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let name = entry.name()?;
        if entry.is_file() && name != manifest::MANIFEST_NAME {
            return Ok(name.to_string());
        }
    }

    bail!("Backup archive contained no file...")
}

/// Return the only regular file directly inside `dir`.
pub(super) fn single_file_in(dir: &Path) -> Result<PathBuf> {
    let mut files = fs::read_dir(dir)?
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file());
    let first = files
        .next()
        .context("Backup archive contained no file...")?;
    if files.next().is_some() {
        bail!("Backup archive contained more than one file for a single-file save...");
    }
    Ok(first)
}
