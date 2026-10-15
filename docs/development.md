# Development

## Project layout

```text
src/
  main.rs          # CLI entry point: parses arguments and dispatches
  lib.rs           # public library surface
  cli.rs           # clap commands and Launcher enum
  config.rs        # config loading / defaults
  titledb.rs       # titles.toml / titles.json: user-supplied names
  gametdb.rs       # GameTDB wiitdb.xml: GameCube and Wii titles
  commands/        # one module per CLI subcommand, plus shared helpers
  backup/
    mod.rs         # backup, restore, delete, prune, describe
    archive.rs     # zip creation and extraction
    crypto.rs      # encryption / password handling
    integrity.rs   # SHA-256 checksums and sidecar files
  tui/             # terminal UI implementation
  launchers/       # per-emulator discovery logic

tests/
  backup/          # backup, archive, crypto, checksum, and restore tests
  config.rs        # config parsing tests
  gametdb.rs       # GameTDB XML reader tests
  launchers.rs     # launcher discovery tests
  theme.rs         # theme selection and saving tests
  titledb.rs       # title database tests
docs/              # this documentation
```

## Running tests

```bash
cargo test
```

Unit tests live next to the code they exercise (`#[cfg(test)]` modules). Integration tests live in `tests/` and exercise the public library API with temporary directories.

## Code style

```bash
cargo fmt
cargo clippy --all-targets
```

## Design notes

- `Emulator::find_games` receives `Option<&Config>` so launcher-specific logic (title DB, Steam mode) can be injected rather than reloading global state.
- Backup archives are plain ZIP files. Encrypted backups are `zip.enc` files produced with ChaCha20-Poly1305.
- A `.sha256` sidecar file is written next to each archive; restore verifies it before writing anything back.
- CLI handlers collect data first, then print in either text or JSON based on `--format`.
- `Emulator::find_games` receives `Option<&Config>` so it can use title databases and Steam mode without reloading global state.

## Adding a new launcher

1. Create `src/launchers/<name>.rs` implementing the `Emulator` trait.
2. Add the module to `src/launchers/mod.rs`.
3. Add the variant to `Launcher` in `src/cli.rs`, and add its arms to `Display`, `get_save_location`, and `find_games`.
4. In `src/config.rs`, add a field to `EmulatorPaths` and its `Default` impl, plus the env var name and match arm in `Config::get_launcher_path`.
5. Add the launcher to `LAUNCHER_CANDIDATES` in `src/tui/app.rs` so it appears in the TUI.
6. Add discovery tests under `tests/launchers.rs`, using temporary directories as fixtures. The round-trip test there checks the CLI name automatically.
7. Update `README.md`, `docs/launchers.md`, `docs/configuration.md`, and `docs/CHANGELOG.md`.

## Platform-specific code

Code that only runs on a platform you can't test on (currently macOS) must carry a marker comment directly above its `#[cfg(...)]` attribute:

```rust
// UNTESTED: written without access to a Mac. Verify before relying on it.
#[cfg(target_os = "macos")]
```

Search for `UNTESTED` to see everything that still needs verification.
