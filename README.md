# Pandora

<div align="center">

![Image](assets/logo.png "Pandora")

Store your gamesaves in Pandora's Box.

</div>

## Features

>[!note]
> Backups are stored in `~/.local/share/pandora/backups/{launcher}/{game}/` on linux and `C:\Users\{Username}\AppData\Roaming\pandora\backups\{launcher}\{game}\
` on windows.

- [x] Source Detection
- [x] Zip Archival
- [x] Encryption
- [] Configuration File

- [x] TUI

- [ ] Network

## Launchers

>[!note]
> More launchers coming soon!

- [x] Citra
- [x] Dolphin
- [x] Steam
- [x] Torzu
- [x] Ryujinx
- [x] Yuzu
- [x] PCSX2
- [x] Cemu
- [x] Citron
- [x] ShadPS4

## Installation

### Binaries

Download the latest release for your platform from the [Pandora Releases](https://codeberg.org/BarryLabs/pandora/releases) page.

### Source Code

```bash
# Clone the Source Code
git clone https://codeberg.org/BarryLabs/pandora.git

# Build the Binary with Cargo
cargo build --release
```

## Usage

```bash
# Init configuration file
pandora init

# Launch TUI
pandora tui

# List detected game sources
pandora list

# List games for a specific launcher
pandora list steam

# Backup a game (latest save)
pandora backup steam "Elden Ring"

# Restore latest backup
pandora restore steam "Elden Ring"

# Restore specific backup
pandora restore steam "Elden Ring" 20240115_143022

# Encrypt backup
pandora backup -e steam "Elden Ring"

# Restore encrypted backup
pandora restore steam "Elden Ring"
```

## Configuration

### Environment Variables

Override auto-detection for non-standard installs:

```bash
STEAM_PATH=/mnt/games/steam
```

### Configuration File

*Finish Configuration File*
