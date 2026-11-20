//! Writing a file in one step, so a failed write never leaves a half file behind.

use super::file::parent_of;
use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;

/// Write to a temporary file first, so a failure never leaves a partial file.
pub(super) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(parent_of(path))
        .context("Failed to create a temporary file...")?;

    temp.write_all(bytes).context("Failed to write output...")?;
    temp.as_file()
        .sync_all()
        .context("Failed to sync output...")?;

    let temp_path = temp.into_temp_path();
    crate::file::replace_file(&temp_path, path)
        .with_context(|| format!("Failed to create output file: {}...", path.display()))?;
    crate::file::restrict(path)
        .with_context(|| format!("Failed to protect output file: {}...", path.display()))?;

    Ok(())
}
