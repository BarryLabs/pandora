# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

## [0.7.0] - 2026-10-14

### Added

- Dolphin game names come from GameTDB's `wiitdb.xml`, placed next to `config.toml`. Names show the base game, for example `Super Mario Sunshine` for `GMSE`. The file is not shipped with Pandora.
- TUI color themes: Pastel (the default), Dracula, and Catppuccin Mocha. Press `t` to switch. The choice is saved to `ui.theme` in the config file, and only that key is changed.
- Mesen launcher (Mesen2). Battery saves are read from `Saves/` in Mesen2's home folder.
- Nestopia launcher. Save folder must be set with `paths.nestopia` or `NESTOPIA_PATH`.
- SameBoy launcher. Scans a ROM folder for `<rom>.sav` files next to `.gb` or `.gbc` ROMs.
- ScummVM launcher. Save slots (`<target>.NNN`) are read from `$XDG_DATA_HOME/scummvm/saves`. Linux only for automatic discovery.
- Mednafen launcher. Save files are read from `sav/` under `~/.mednafen`, or `MEDNAFEN_PATH`.
- MAME launcher. NVRAM is read from the `nvram/` folder, checked under `~/.mame` by convention. Set `MAME_PATH` for other locations.
- Vita3K launcher. Saves are read from `ux0/user/<id>/savedata` in its preferences folder.
- ares launcher. Pandora reads a saves folder that you set in ares. ares' default, saves beside each ROM, is not supported.
- Lutris launcher (Linux). Each Wine game's prefix is backed up as a whole. Native games are skipped. Adds a dependency on `serde_yaml_ng` to read Lutris game files.
- RetroArch launcher. Saves are read from the folder set in `retroarch.cfg` (`savefile_directory`), and core-sorted saves are labelled with the core name. Set `paths.retroarch` or `RETROARCH_PATH` to override the config directory.

### Changed
- Dependencies upgraded to current major versions: argon2 0.6, chacha20poly1305 0.11, dirs 7, zip 9, and quick-xml 0.42. Encrypted backups and archives are unchanged. Files written by 0.7.0 restore with this build, and the reverse also works.

- Steam `Saves` mode entries are named after the game (for example `RuneScape: Dragonwilds (Steam data)`) instead of `Steam_<appid>`, `Proton_<appid>`, and `ProtonPrefix_<appid>`. Existing backups stored under the old folder names must be renamed to match before `pandora backups` shows them.
- Dolphin lists one entry per GameCube game on each memory card, named by game code (or title database name). Each entry backs up and restores only that game's save files. Wii titles are named by their game code. Backups stored under the old `GC_*` and `Wii_*` names must be renamed to be listed.
- macOS save-location code is marked `UNTESTED` in the source, and the docs say macOS support is best-effort.
- Environment variable names are now uniform. Launchers use `<LAUNCHER>_PATH`, Pandora's own paths use `PANDORA_*_PATH`, and `PANDORA_PASSWORD` is unchanged. Renamed: `PANDORA_CONFIG` to `PANDORA_CONFIG_PATH`, `PANDORA_BACKUP_DIR` to `PANDORA_BACKUP_PATH`, and `STEAM_LIBRARY` to `STEAM_LIBRARY_PATH`. The old names still work as fallbacks.

### Fixed

- Azahar Linux discovery looked in the wrong folder. Upstream keeps Azahar data in `azahar-emu`, and the module used `azahar`, so Linux installs were never found. Azahar also reads the old Lime3DS folder (`lime3ds-emu`), which covers existing Lime3DS saves.
- CLI launcher names now match the names printed in output and used in the docs. `melonds` and `mupen64plus` were rejected before. **Breaking:** the old spellings `melon-ds` and `mupen64-plus` are no longer accepted; use `melonds` and `mupen64plus`.

## [0.6.0] - 2026-10-14

### Added

- Ten new launchers: Azahar, DuckStation, Flycast, MelonDS, mGBA, Mupen64Plus, PPSSPP, RPCS3, Xemu, and Xenia. The `Launcher` enum now has 19 variants.
- `pandora config` now reports whether the config file is `valid`, `not found` (defaults in use), or `INVALID` with the parse error.
- Encrypted archives use a versioned format (v2) that stores the Argon2 cost parameters in a header. The header is authenticated as associated data, so tampering with it makes decryption fail.
- Encryption rejects out-of-range Argon2 settings before writing anything. Decryption rejects out-of-range header values before running the key derivation. Limits: memory 8 × lanes to 1 GiB, iterations 1 to 100, lanes 1 to 16.
- `restore_with_report` returns a `RestoreReport` with how the archive was verified. The CLI prints a warning when a backup has no checksum.
- `integrity::checksum_status` returns `Valid`, `Mismatch`, or `Missing`, so a missing sidecar is no longer treated as verified.
- `integrity::sidecar_path` is the single place that builds the `.sha256` path.
- New tests: `tests/crypto_format.rs`, `tests/restore_safety.rs`, `tests/integrity.rs`, and `sanitize` coverage in `tests/backup_helpers.rs`.

### Changed

- **Encrypted archives written by this version cannot be decrypted by older Pandora builds.** Legacy (headerless) archives can still be read by this version.
- Restore extracts into a staging directory beside the save and swaps it into place only after extraction succeeds. If the swap fails, the previous saves are moved back.
- The restore lock is created atomically (`create_new`). The lock file name is now `<target>.pandora_restore_lock`; the old name replaced the target's extension.
- A malformed `config.toml` or `titles.toml` is now an error for commands that use configuration, instead of being silently ignored. A `PANDORA_CONFIG` path that does not exist is also an error. Missing config files still mean defaults.
- `src/main.rs` is now a dispatcher. Command handlers live in `src/commands/`, with shared helpers in `src/commands/shared.rs`.
- `src/utils.rs` is split into `archive` (zip creation and extraction, exclusion globs) and `integrity` (SHA-256 and sidecar checksums).
- Backup code now lives in `src/backup/`: `mod.rs` (backup, restore, delete, prune, describe), `archive.rs`, `crypto.rs`, and `integrity.rs`. The public paths moved: `pandora::archive` is now `pandora::backup::archive`, and likewise for `crypto` and `integrity`.
- Backup-related integration tests moved to `tests/backup/`, which builds as a single test binary.

### Removed

- `pandora::utils` module. Use `pandora::archive` or `pandora::integrity`.
- `clear_dir`, which no longer had callers after the staged restore change.

### Fixed

- A restore could delete the live save before a failed extraction, leaving nothing in place.
- Restore lock files could collide for game names with multiple dots (for example `Game.A` and `Game.B`).
- A backup with a missing checksum sidecar was reported as verified.
- A malformed config file was silently replaced with defaults.
- `backup.pre_restore_backup = false` was ignored, and a safety backup was always written before a restore. The setting now works.
- Encrypted backups left a plaintext `.zip.sha256` checksum behind after the plaintext archive was removed.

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
