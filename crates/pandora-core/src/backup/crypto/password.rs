//! Asking for the password, or reading it from a file.
//!
//! Passwords are never read from the environment. Environment variables are
//! visible to other processes of the same user on Linux (through
//! `/proc/<pid>/environ`), are inherited by every child process, and end up in
//! crash dumps. A password file with private permissions has none of those
//! problems, so automation uses one instead.

use anyhow::{Context, Result, bail};
use std::io::Read;
use zeroize::Zeroizing;

/// The environment variable naming a file that holds a password.
///
/// It names a file rather than the password itself, so the secret stays out of
/// the environment. The file's first line is the password, without the line
/// ending, so a trailing space is kept.
pub const PASSWORD_FILE_VAR: &str = "PANDORA_PASSWORD_FILE";

/// Read a password from the file named by [`PASSWORD_FILE_VAR`], if it is set.
///
/// The file is only read when its owner is the current user and nobody else
/// can read it; a text editor that left it world-readable is refused rather
/// than trusted.
pub fn password_from_env_file() -> Result<Option<Zeroizing<String>>> {
    let Some(path) = std::env::var_os(PASSWORD_FILE_VAR) else {
        return Ok(None);
    };

    let mut file = std::fs::File::open(&path).with_context(|| {
        format!("Failed to open the password file named by {PASSWORD_FILE_VAR}...")
    })?;
    require_private(&file, std::path::Path::new(&path))?;

    let mut text = Zeroizing::new(String::new());
    file.read_to_string(&mut text)
        .with_context(|| format!("Failed to read the password file {PASSWORD_FILE_VAR}..."))?;

    let pass = text
        .strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(&text);
    if pass.is_empty() {
        bail!("The password file named by {PASSWORD_FILE_VAR} is empty...");
    }
    Ok(Some(Zeroizing::new(pass.to_string())))
}

/// Refuse a password file other users could read, or that is a link.
#[cfg(unix)]
fn require_private(file: &std::fs::File, path: &std::path::Path) -> Result<()> {
    use std::os::unix::fs::MetadataExt as _;
    let meta = file.metadata()?;
    if !meta.is_file() {
        bail!("The password file must be a regular file, not a link or device...");
    }
    if meta.mode() & 0o077 != 0 {
        bail!(
            "The password file {} is readable by other users. Run `chmod 600` on it and try again...",
            path.display()
        );
    }
    if meta.uid() != rustix_uid() {
        bail!(
            "The password file {} is not owned by you...",
            path.display()
        );
    }
    Ok(())
}

#[cfg(unix)]
fn rustix_uid() -> u32 {
    // SAFETY: `geteuid` takes no arguments and cannot fail.
    #[allow(unsafe_code)]
    unsafe {
        libc::geteuid()
    }
}

#[cfg(not(unix))]
fn require_private(file: &std::fs::File, _path: &std::path::Path) -> Result<()> {
    if !file.metadata()?.is_file() {
        bail!("The password file must be a regular file...");
    }
    Ok(())
}

/// Read a password from [`PASSWORD_FILE_VAR`], or ask the user.
///
/// The password is wiped from memory when the returned value is dropped.
pub fn read_password(label: &str) -> Result<Zeroizing<String>> {
    if let Some(pass) = password_from_env_file()? {
        return Ok(pass);
    }

    rpassword::prompt_password(format!("{label}: "))
        .map(Zeroizing::new)
        .with_context(|| format!("Failed to read {}...", label.to_lowercase()))
}

/// Ask for a password once.
pub fn get_password() -> Result<Zeroizing<String>> {
    let pass = read_password("Enter password")?;
    if pass.trim().is_empty() {
        bail!("Password cannot be empty...");
    }
    Ok(pass)
}

/// Ask for a password twice, and check that both are the same.
///
/// Like [`read_password`], this reads [`PASSWORD_FILE_VAR`] instead of
/// prompting when it is set.
pub fn get_password_confirm() -> Result<Zeroizing<String>> {
    if let Some(pass) = password_from_env_file()? {
        return Ok(pass);
    }

    let pass = Zeroizing::new(
        rpassword::prompt_password("Enter encryption password: ")
            .context("Failed to read password...")?,
    );
    let confirm = Zeroizing::new(
        rpassword::prompt_password("Confirm password: ")
            .context("Failed to read password confirmation...")?,
    );
    if pass != confirm {
        bail!("Passwords do not match...");
    }
    if pass.is_empty() {
        bail!("Password cannot be empty...");
    }
    Ok(pass)
}
