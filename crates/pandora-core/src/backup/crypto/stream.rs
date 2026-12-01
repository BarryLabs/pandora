//! Encrypting a stream as it is written, so the plaintext never sits on disk.

use crate::config::EncryptionSettings;
use anyhow::{Context, Result};
use chacha20poly1305::ChaCha20Poly1305;
use std::io::Write;

use super::file::write_chunk;
use super::format::{
    CHUNK_LEN, FORMAT_V4, HEADER_LEN, KdfParams, NONCE_LEN, SALT_LEN, build_header,
};
use super::key::{cipher_for, derive_key};

/// A writer that encrypts whatever is written to it, in the same format as
/// [`encrypt_file`].
///
/// This lets an archive be written straight into an encrypted file. The
/// plaintext never exists on disk. Call [`StreamEncryptor::finish`] to write the
/// last chunk and the end marker; a stream that is dropped without finishing
/// is not a valid file and cannot be decrypted.
pub struct StreamEncryptor<W: Write> {
    out: W,
    cipher: ChaCha20Poly1305,
    prefix: Vec<u8>,
    base_nonce: [u8; NONCE_LEN],
    buf: Vec<u8>,
    index: u64,
}

impl<W: Write> StreamEncryptor<W> {
    /// Start an encrypted stream, writing the header to `out` straight away.
    pub fn new(mut out: W, password: &str, settings: &EncryptionSettings) -> Result<Self> {
        let params = KdfParams::from_settings(settings);
        params.validate()?;

        let salt: [u8; SALT_LEN] = rand::random();
        let base_nonce: [u8; NONCE_LEN] = rand::random();
        let header = build_header(params, FORMAT_V4);
        let key = derive_key(password.as_bytes(), &salt, params)?;
        let cipher = cipher_for(&key)?;

        let mut prefix = Vec::with_capacity(HEADER_LEN + SALT_LEN + NONCE_LEN);
        prefix.extend_from_slice(&header);
        prefix.extend_from_slice(&salt);
        prefix.extend_from_slice(&base_nonce);

        out.write_all(&prefix)
            .context("Failed to write header...")?;

        Ok(Self {
            out,
            cipher,
            prefix,
            base_nonce,
            buf: Vec::with_capacity(CHUNK_LEN),
            index: 0,
        })
    }

    fn emit_chunk(&mut self) -> std::io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let plaintext = std::mem::take(&mut self.buf);
        write_chunk(
            &mut self.out,
            &self.cipher,
            &self.prefix,
            &self.base_nonce,
            self.index,
            &plaintext,
        )
        .map_err(|e| std::io::Error::other(e.to_string()))?;
        self.index = self
            .index
            .checked_add(1)
            .ok_or_else(|| std::io::Error::other("Too many encrypted chunks"))?;
        self.buf = plaintext;
        self.buf.clear();
        Ok(())
    }

    /// Write the final chunk and the end marker, flush, and return the
    /// underlying writer.
    pub fn finish(mut self) -> Result<W> {
        self.emit_chunk()
            .context("Failed to write encrypted chunk...")?;
        write_chunk(
            &mut self.out,
            &self.cipher,
            &self.prefix,
            &self.base_nonce,
            self.index,
            &[],
        )
        .context("Failed to write authenticated end of stream...")?;
        self.out
            .flush()
            .context("Failed to flush the encrypted stream...")?;
        Ok(self.out)
    }
}

impl<W: Write> Write for StreamEncryptor<W> {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let mut rest = data;
        while !rest.is_empty() {
            let room = CHUNK_LEN - self.buf.len();
            let take = room.min(rest.len());
            self.buf.extend_from_slice(&rest[..take]);
            rest = &rest[take..];
            if self.buf.len() == CHUNK_LEN {
                self.emit_chunk()?;
            }
        }
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.out.flush()
    }
}
