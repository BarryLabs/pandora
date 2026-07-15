# Installation

## Requirements

- Rust toolchain (latest stable)
- Git

## Build from source

```bash
git clone <repository-url>
cd pandora
cargo build --release
```

The binary will be at `target/release/pandora`.

## Install locally

```bash
cargo install --path .
```

Then make sure `~/.cargo/bin` is on your `PATH`.

## Cross-compilation

`Cargo.toml` defines release profiles suitable for static or portable builds. For platform-specific packaging, refer to the `platforms` file and devenv configuration in this repo.
