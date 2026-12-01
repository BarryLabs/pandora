//! The constants, the key-derivation settings, and the header.

use crate::config::EncryptionSettings;
use anyhow::{Result, bail};

pub(super) const MAGIC: &[u8; 4] = b"PNDR";
pub(super) const FORMAT_V2: u8 = 2;
pub(super) const FORMAT_V3: u8 = 3;
pub(super) const FORMAT_V4: u8 = 4;
pub(super) const HEADER_LEN: usize = MAGIC.len() + 1 + 12;
pub(super) const SALT_LEN: usize = 16;
pub(super) const NONCE_LEN: usize = 12;
pub(super) const TAG_LEN: usize = 16;
pub(super) const KEY_LEN: usize = 32;

/// The largest chunk encrypted at once. This is the memory one operation needs,
/// however large the file is.
pub(super) const CHUNK_LEN: usize = 1024 * 1024;

/// How many Argon2 lanes to use.
pub(super) const LANES: u32 = 4;
/// Limits on the Argon2 settings, so a crafted file cannot make us use an
/// unreasonable amount of memory or time.
pub(super) const MAX_MEMORY_KIB: u32 = 1024 * 1024; // 1 GiB
pub(super) const MAX_ITERATIONS: u32 = 100;
pub(super) const MAX_LANES: u32 = 16;

/// Argon2id cost parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct KdfParams {
    pub(super) memory_kib: u32,
    pub(super) iterations: u32,
    pub(super) lanes: u32,
}

impl KdfParams {
    pub(super) const fn from_settings(settings: &EncryptionSettings) -> Self {
        Self {
            memory_kib: settings.argon_memory,
            iterations: settings.argon_iterations,
            lanes: LANES,
        }
    }

    pub(super) fn validate(self) -> Result<()> {
        if !(1..=MAX_LANES).contains(&self.lanes) {
            bail!("Argon2 lanes must be between 1 and {MAX_LANES}...");
        }
        if self.memory_kib < 8 * self.lanes || self.memory_kib > MAX_MEMORY_KIB {
            bail!(
                "Argon2 memory must be between {} and {} KiB...",
                8 * self.lanes,
                MAX_MEMORY_KIB
            );
        }
        if !(1..=MAX_ITERATIONS).contains(&self.iterations) {
            bail!("Argon2 iterations must be between 1 and {MAX_ITERATIONS}...");
        }
        Ok(())
    }

    pub(super) fn to_bytes(self) -> [u8; 12] {
        let mut out = [0u8; 12];
        out[0..4].copy_from_slice(&self.memory_kib.to_le_bytes());
        out[4..8].copy_from_slice(&self.iterations.to_le_bytes());
        out[8..12].copy_from_slice(&self.lanes.to_le_bytes());
        out
    }

    pub(super) fn from_bytes(bytes: &[u8]) -> Self {
        let word = |i: usize| {
            let mut buf = [0u8; 4];
            buf.copy_from_slice(&bytes[i * 4..i * 4 + 4]);
            u32::from_le_bytes(buf)
        };
        Self {
            memory_kib: word(0),
            iterations: word(1),
            lanes: word(2),
        }
    }
}

pub(super) fn build_header(params: KdfParams, version: u8) -> [u8; HEADER_LEN] {
    let mut header = [0u8; HEADER_LEN];
    header[0..4].copy_from_slice(MAGIC);
    header[4] = version;
    header[5..HEADER_LEN].copy_from_slice(&params.to_bytes());
    header
}
