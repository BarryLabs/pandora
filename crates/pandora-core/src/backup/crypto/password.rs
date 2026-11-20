//! Asking for the password, or reading it from the environment.

use anyhow::{Context, Result, bail};
use zeroize::Zeroizing;

/// Read a password from `PANDORA_PASSWORD`, or ask the user.
///
/// The password is wiped from memory when the returned value is dropped.
/// `PANDORA_PASSWORD` is visible to other processes run by the same user, so
/// it is a convenience for scripts you control, not a secure store.
pub fn read_password(label: &str) -> Result<Zeroizing<String>> {
    if let Ok(pass) = std::env::var("PANDORA_PASSWORD") {
        let pass = Zeroizing::new(pass);
        if pass.is_empty() {
            bail!("PANDORA_PASSWORD is set but empty...");
        }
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
/// Like [`read_password`], this returns `PANDORA_PASSWORD` directly when set
/// and non-empty instead of prompting.
pub fn get_password_confirm() -> Result<Zeroizing<String>> {
    if let Ok(pass) = std::env::var("PANDORA_PASSWORD") {
        let pass = Zeroizing::new(pass);
        if pass.is_empty() {
            bail!("PANDORA_PASSWORD is set but empty...");
        }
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
