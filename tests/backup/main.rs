//! Integration tests for backup creation, restore, pruning, archives,
//! checksums, and encryption. Each module lives alongside this file.

mod archive;
mod backup;
mod backup_helpers;
mod crypto;
mod crypto_format;
mod describe_restore;
mod integrity;
mod prune;
mod restore_safety;
