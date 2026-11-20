# Development

## The shape of the project

Pandora is a Cargo workspace with one crate per part.

```
crates/
  pandora-core/     the engine: no interface at all
  pandora-cli/      the `pandora` command
  pandora-tui/      the `pandora-tui` terminal interface
  pandora-gui/      the graphical interface
```

`pandora-core` does everything: finding saves, backing up, restoring, locking
files, checking them. It knows nothing about how any of it is shown. Both
interfaces are built on top of it, and so could a graphical one.

That split is why the core crate has no `ratatui` or `crossterm` in it. If you
add an interface, keep it out of the core.

Inside `pandora-core`, the backup code is grouped by job:

```
backup/
  mod.rs          making backups, and the folders they live in
  archive.rs      zipping and unzipping, and exclude patterns
  crypto.rs       password locking (the encrypted format)
  integrity.rs    SHA-256 checksums
  restore.rs      putting backups back, safely
  listing.rs      reading and describing backups
  maintenance.rs  delete, prune, export/import, trash
  verify.rs       checksum checks and diffs
  manifest.rs     the pandora.json inside each archive
  location.rs     where a path is kept, relative to home
```

## Getting set up

```sh
git clone https://codeberg.org/BarryLabs/pandora
cd pandora
devenv shell      # or just use your own Rust toolchain
```

`devenv` gives you the cross-compilers used for releases. If you do not need
those, a normal Rust toolchain is enough.

## Everyday commands

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all
```

The tests live next to the code they test. The ones in `crates/pandora-core/tests`
use temporary folders, so they never touch your real saves.

## Adding a launcher

1. Create `crates/pandora-core/src/launchers/<name>.rs` with a type that
   implements the `Emulator` trait.
2. Add the module to `crates/pandora-core/src/launchers/mod.rs`.
3. Add a variant to `Launcher` in `crates/pandora-core/src/cli.rs`, and give it
   arms in `Display`, `get_save_location` and `find_games`.
4. Add a field to `EmulatorPaths` in `crates/pandora-core/src/config.rs`, with
   its default, and an arm in `Config::get_launcher_path`.
5. Add the launcher to `LAUNCHER_CANDIDATES` in `crates/pandora-tui/src/app.rs`,
   so it shows up in the terminal interface.
6. Add a test in `crates/pandora-core/tests/launchers.rs`.
7. Update `README.md`, `docs/launchers.md` and `docs/CHANGELOG.md`.

## Things worth knowing

**Saves are found, not assumed.** A launcher returns the folders and files that
hold saves. If a save sits inside a folder that holds several games, the entry
carries the file names that belong to it.

**Restores are safe.** A restore never overwrites your saves directly. The new
files are unpacked next to them first, and only swapped in once everything is
ready. If the swap fails, the old files go back.

**There is always a way back.** A restore keeps a copy of your current saves
before it changes anything, unless you turn that off.

**Locked files are locked properly.** The password is stretched with Argon2,
and the data is sealed with ChaCha20-Poly1305. Each chunk of a file gets its
own nonce, and the header is signed, so a changed file cannot be opened. An
encrypted backup is written as its zip is made (`StreamEncryptor`), so no
unlocked copy is ever written to disk. The format is described in
`crates/pandora-core/src/backup/crypto.rs`.

**Checksums are the point.** Every backup gets a `.sha256` file next to it. A
restore checks it first, and refuses to continue if the archive has changed.

## Platform-specific code

Code you cannot test on the machine you are on must say so, directly above the
`#[cfg]` attribute:

```rust
// UNTESTED: written without access to a Mac. Verify before relying on it.
#[cfg(target_os = "macos")]
```

Search for `UNTESTED` to find everything that still needs checking.

Every launcher looks for its saves in four places: Linux, macOS, Windows, and
the systems that are none of those. The last one is the one people forget,
and leaving it out means the launcher does not build on the BSDs:

```rust
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
let candidates: [Option<PathBuf>; 0] = [];
```

The build checks all three of the other systems, so a missing block is caught
straight away:

```sh
cargo check --workspace --all-targets --target x86_64-pc-windows-msvc
cargo check --workspace --all-targets --target x86_64-apple-darwin
cargo check --workspace --all-targets --target x86_64-unknown-freebsd
```

Two things catch people out on Windows: a file cannot be renamed over one
that is already there (use `pandora_core::file::replace_file`), and some names
cannot be used for files at all (use `pandora_core::file::safe_name`).
