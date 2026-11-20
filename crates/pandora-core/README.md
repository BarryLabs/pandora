# pandora-core

The engine behind [Pandora](https://codeberg.org/BarryLabs/pandora), a game save manager.

This crate has no interface in it. It does everything Pandora does:

- finds the save files of 30 launchers and emulators,
- makes, restores, lists and removes backups,
- locks backups with a password,
- checks backups with a SHA-256 checksum for accidental corruption,
- reads the settings file and the names file.

It is the crate to use when writing a graphical interface, a script, or
anything else that needs to work with game saves.

The plaintext checksum sidecar detects accidental corruption; it is not a
signature and cannot prove that a plaintext archive was not deliberately
changed. Encrypted backups are authenticated by their encryption format.

## Using it

```rust
use pandora_core::cli::Launcher;
use pandora_core::config::Config;

let config = Config::load()?;

for game in Launcher::Yuzu.find_games(Some(&config))? {
    println!("{} at {}", game.name, game.save_path.display());
}
# Ok::<(), anyhow::Error>(())
```

## The other crates

| Crate | What it is |
|-------|------------|
| [`pandora-core`](https://crates.io/crates/pandora-core) | This crate: the work, with no interface |
| [`pandora-cli`](https://crates.io/crates/pandora-cli) | The `pandora` command line |
| [`pandora-tui`](https://crates.io/crates/pandora-tui) | The `pandora-tui` terminal interface |
| [`pandora-gui`](https://crates.io/crates/pandora-gui) | The `pandora-gui` gui interface |

## Documentation

<https://docs.rs/pandora-core>

## License

GPL-3.0-or-later.
