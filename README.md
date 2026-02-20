# Pandora

Store your gamesaves in a box...Pandora's Box.

This project aims to make gaming convenient by making it portable.

## Sources

- [x] Citra
- [x] Dolphin
- [x] Steam
- [x] Torzu
- [x] Ryujinx
- [x] Yuzu
- [ ] Cemu
- [ ] PPSSPP
- [ ] shadPS4
- [ ] RPCS3
- [ ] Xenia
- [ ] cxbx-Reloaded
- [ ] Flycast
- [ ] RetroArch
- [ ] DuckStation
- [ ] mupen64plus

## Features

> [!note]
> More features to come!

- [x] Source Detection
- [x] Zip Archival
- [ ] Encryption?
- [ ] Network Storage Support?

- [ ] TUI?
- [ ] GUI?

## Installation

```bash
cargo build --release
```

## Usage

```bash
# List detected game sources
pandora list

# List games for a specific launcher
pandora list steam
pandora list dolphin

# Backup a game (latest save)
pandora backup steam "Elden Ring"

# Restore latest backup
pandora restore steam "Elden Ring"

# Restore specific backup
pandora restore steam "Elden Ring" --backup 20240115_143022
```

Backups are stored in `~/.local/share/pandora/backups/<launcher>/<game>/`.

## Environment Variables

Override auto-detection for non-standard installs:

```bash
STEAM_PATH=/mnt/games/Steam
```
