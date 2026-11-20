# Install

Pandora comes in parts. Install what you want.

| Part | What it is | Command |
|------|------------|---------|
| CLI | Everything, from the command line | `pandora` |
| TUI | The same things, with a keyboard-driven interface | `pandora-tui` |
| GUI | The same things, in a window | `pandora-gui` |


## With cargo

```sh
cargo install pandora-cli      # the command line
cargo install pandora-tui      # the terminal interface
cargo install pandora-gui      # the graphical interface
cargo install pandora-cli pandora-tui pandora-gui   # all of them
```

Want the command line without the terminal libraries? That is a smaller build:

```sh
cargo install pandora-cli --no-default-features
```

Make sure `~/.cargo/bin` is on your `PATH`.

### Straight from the repository

This needs no crates.io account and always gives you the newest code:

```sh
cargo install --git https://codeberg.org/BarryLabs/pandora pandora-cli
cargo install --git https://codeberg.org/BarryLabs/pandora pandora-tui
```

## From the releases page

Every release has one archive per part and per platform:

```text
pandora-v0.8.0-linux-x86_64-musl.tar.gz       the command line
pandora-tui-v0.8.0-linux-x86_64-musl.tar.gz   the terminal interface
```

Download the one you want, unpack it, and move the binary somewhere on your
`PATH`:

```sh
tar xzf pandora-v0.8.0-linux-x86_64-musl.tar.gz
install -m 755 pandora-v0.8.0-linux-x86_64-musl/pandora ~/.local/bin/
```

### The install script

This works out your system, downloads the right archive, and puts the binaries
in `~/.local/bin`:

```sh
# both
curl -fsSL https://codeberg.org/BarryLabs/pandora/raw/branch/main/install.sh | sh

# just the command line
curl -fsSL https://codeberg.org/BarryLabs/pandora/raw/branch/main/install.sh | sh -s -- cli

# just the terminal interface
curl -fsSL https://codeberg.org/BarryLabs/pandora/raw/branch/main/install.sh | sh -s -- tui
```

Two settings are available:

| Setting | What it does |
|---------|--------------|
| `PREFIX` | Where to install. Default `~/.local` |
| `VERSION` | Which release to install. Default the newest |

```sh
PREFIX=/usr/local VERSION=0.8.0 sh install.sh cli
```

## From source

```sh
git clone https://codeberg.org/BarryLabs/pandora
cd pandora
cargo build --release
```

The binaries are in `target/release/`:

```text
target/release/pandora       the command line
target/release/pandora-tui   the terminal interface
```

To build only one of them:

```sh
cargo build --release -p pandora-cli
cargo build --release -p pandora-tui
cargo build --release -p pandora-gui
```

## What you need

- **The prebuilt binaries** need nothing.
- **The terminal interface** needs a terminal that understands escape sequences.
  Any modern terminal does.
- **Building from source** needs Rust 1.95 or newer.

## Which systems are supported

| System | Command line | Terminal interface | Graphical interface |
|---|---|---|---|
| Linux | yes | yes | yes |
| macOS | yes | yes | yes |
| Windows | yes | yes | yes |
| FreeBSD | yes | yes | yes |

Every system builds from source with `cargo build --release`.

Support is checked by building for each system in CI. Only Linux, Windows and
macOS run the tests there, so the other systems are built, not tested.

## Where Pandora puts things

| | Linux | macOS | Windows | The BSDs |
|---|---|---|---|---|
| Settings | `~/.config/pandora/` | `~/Library/Application Support/pandora/` | `%APPDATA%\pandora\` | `~/.config/pandora/` |
| Backups | `~/.local/share/pandora/backups/` | `~/Library/Application Support/pandora/backups/` | `%LOCALAPPDATA%\pandora\backups\` | `~/.local/share/pandora/backups/` |

Run `pandora config` to see the exact paths on your machine.
