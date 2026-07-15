# Configuration

Pandora looks for a config file in this order:

1. The path in the `PANDORA_CONFIG` environment variable.
2. The platform-specific config directory, e.g.:
   - Linux: `~/.config/pandora/config.toml`
   - macOS: `~/Library/Application Support/pandora/config.toml`
   - Windows: `%APPDATA%\pandora\config.toml`

## Creating a config

```bash
pandora init
```

This writes a starter `config.toml`.

## Example config

```toml
[paths]
# Override default save-data discovery for any launcher.
yuzu = "/home/me/.local/share/yuzu"
steam = "/home/me/.local/share/Steam"
backup_dir = "/home/me/backups/pandora"

[backup]
compression_level = 6
pre_restore_backup = true
retention_count = 5
exclude_patterns = ["*.tmp", "cache"]
steam_mode = "saves"   # or "installs"

[encryption]
# Argon2 parameters used when deriving encryption keys.
argon_memory = 65536
argon_iterations = 3

[ui]
assume = false
```

## Environment variable overrides

Each launcher path can be overridden with an environment variable:

| Launcher   | Variable            |
|------------|---------------------|
| Azahar     | `AZAHAR_PATH`       |
| Cemu       | `CEMU_PATH`         |
| Citra      | `CITRA_PATH`        |
| Citron     | `CITRON_PATH`       |
| Dolphin    | `DOLPHIN_PATH`      |
| DuckStation| `DUCKSTATION_PATH`  |
| Flycast    | `FLYCAST_PATH`      |
| melonDS    | `MELONDS_PATH`      |
| mGBA       | `MGBA_PATH`         |
| Mupen64Plus| `MUPEN64PLUS_PATH`  |
| PCSX2      | `PCSX2_PATH`        |
| PPSSPP     | `PPSSPP_PATH`       |
| RPCS3      | `RPCS3_PATH`        |
| shadPS4    | `SHADPS4_PATH`      |
| Steam      | `STEAM_PATH`        |
| Torzu      | `TORZU_PATH`        |
| Xemu       | `XEMU_PATH`         |
| Xenia      | `XENIA_PATH`        |
| Yuzu       | `YUZU_PATH`         |

You can also set `PANDORA_BACKUP_DIR` to override `paths.backup_dir`.

## Title database

Launchers that use technical IDs (Yuzu, Citron, Torzu) can display friendly game names if you provide a title database.

Create `titles.toml` or `titles.json` next to your `config.toml`:

```toml
[titles]
"yuzu:0100000000010000" = "The Legend of Zelda: Breath of the Wild"
"steam:1234560" = "Hades"
```

Keys are lowercase: `<launcher>:<id>`.
