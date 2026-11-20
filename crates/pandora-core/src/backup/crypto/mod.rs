//! Locking backups with a password.
//!
//! # Format
//!
//! ```text
//! 0    4    magic "PNDR"
//! 4    1    version (3)
//! 5    12   Argon2 settings: memory, iterations, lanes
//! 17   16   salt
//! 33   12   base nonce
//! 45   ...  chunks
//! ```
//!
//! Each chunk is a little-endian `u32` length, the ciphertext, and a 16-byte
//! tag. A length of zero ends the file.
//!
//! Every chunk gets its own nonce, derived from the base nonce and the chunk
//! number. The header, the chunk number, and the chunk length are all signed,
//! so changing any of them makes decryption fail.
//!
//! Chunks are encrypted one at a time, so locking a backup never needs more
//! than a chunk of memory, however large the backup is.
//!
//! Older files are still read: version 2 encrypted the whole file at once, and
//! version 1 had no header at all.

mod atomic;
mod file;
mod format;
mod key;
mod legacy;
mod password;
mod stream;
mod v3;

pub use file::{decrypt_file, encrypt_file};
pub use password::{get_password, get_password_confirm, read_password};
pub use stream::StreamEncryptor;
