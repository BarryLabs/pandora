#![allow(unsafe_code)] // `std::env::set_var` is unsafe in edition 2024.

//! Integration tests for backup creation, restore, pruning, archives,
//! checksums, and encryption. Each module lives alongside this file.

mod archive;
mod archive_times;
mod backup;
mod backup_helpers;
mod compression;
mod crypto_format;
mod describe_restore;
mod integrity;
mod manifest;
mod pack;
mod password_env;
mod prune;
mod restore_safety;
mod stream_encrypt;
