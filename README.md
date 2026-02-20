# Pandora

Store your gamesaves in a box.

## Supported Sources

| Platform | Auto-Detection | Notes |
|----------|---------------|-------|
| **Steam** | ✅ Linux/Windows/macOS | Includes Flatpak/Snap installs |
| **Yuzu** | ✅ | Nintendo Switch |
| **Torzu** | ✅ | Nintendo Switch |
| **Ryujinx** | ✅ | Nintendo Switch |
| **Dolphin** | ✅ | GameCube/Wii |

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
RYUJINX_PATH=/opt/ryujinx
```
