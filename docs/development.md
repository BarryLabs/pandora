# Development

## Project layout

```text
src/
  main.rs          # CLI entry point: parses arguments and dispatches
  lib.rs           # public library surface
  cli.rs           # clap commands and Launcher enum
  config.rs        # config loading / defaults
  titledb.rs       # title database loading / resolution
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
  launchers.rs     # launcher discovery tests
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
3. Add the matching variant to `src/cli.rs` and wire it through the dispatch methods.
4. Add a path field to `EmulatorPaths` in `src/config.rs` if users should be able to configure it.
5. Add tests under `src/launchers/<name>.rs` and/or `tests/launchers.rs`.
