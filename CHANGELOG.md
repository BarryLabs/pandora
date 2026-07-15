# Changelog

All notable changes to this project will be documented in this file.

## [0.5.2]

### Added

- `backups <launcher> [game]` command to list backup timestamps, sizes, and encryption status.
- `prune [launcher] [game] [--dry-run]` command to enforce `backup.retention_count` cleanup.
- `status` command to show detected launchers, games, backup counts, and outdated saves.
- Human-readable title database support via `titles.toml`/`titles.json` for title-ID-based launchers.
- Steam `saves` mode via `backup.steam_mode = "saves"` to back up `userdata/` and Proton prefixes instead of install directories.
- SHA-256 sidecar checksums are written with every backup and verified on restore.
- Restore lockfiles prevent concurrent restores of the same save target.
- New tests for config parsing, backup/restore round-trip, Yuzu launcher discovery, backup deletion, env-var password support, pruning, restore previews, and checksums.
- `restore` now requires `--force` to confirm overwriting current saves; `--dry-run` previews what would be restored.
- `delete <launcher> <game> <backup-id>` command for removing backups from the CLI.
- `config [--show]` command to inspect the active config path and contents.
- `backup --output <PATH>` now supports both directory targets and explicit archive file names.
- Added `#[serde(default)]` to config structs so partial config files deserialize correctly.
- Added `PANDORA_PASSWORD` env var support for non-interactive password entry.

### Changed

- Replaced duplicated per-launcher detection logic with the `launchers::Emulator` trait.
- Moved the `Game` model into `src/lib.rs` and removed the `src/models.rs` module.
- Refactored command handling in `src/main.rs` into focused helper functions.
- `Config::from_file` is now public.

### Fixed

- Partial config files no longer fail to parse; missing sections fall back to defaults.
- `Config::save_example` no longer falls back to a literal `"~"` path when the home directory is unavailable.
- `restore` without `--force` now exits with a non-zero status instead of silently succeeding.
- TUI list scrolling now keeps the viewport sticky: `ListState` is persisted across redraws so the list does not jump when moving the selection back up from the bottom.

### Removed

- `src/models.rs` (content moved to `src/lib.rs`).
