# Configuration

Pandora looks for a config file in this order:

1. The path in the `PANDORA_CONFIG_PATH` environment variable.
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
theme = "pastel"   # or "dracula", "catppuccin-mocha"
```

## Theme

The TUI has three themes: `pastel` (the default), `dracula`, and `catppuccin-mocha`. Press `t` in the TUI to switch to the next one. The choice is saved to `ui.theme` in the config file.

When the theme is saved, only `ui.theme` changes. Other keys in the file are kept, but comments and formatting are not, because the file is rewritten from its parsed contents.

## Environment variable overrides

Each launcher path can be overridden with an environment variable:

| Launcher   | Variable            |
|------------|---------------------|
| ares       | `ARES_PATH`         |
| Azahar     | `AZAHAR_PATH`       |
| Cemu       | `CEMU_PATH`         |
| Citra      | `CITRA_PATH`        |
| Citron     | `CITRON_PATH`       |
| Dolphin    | `DOLPHIN_PATH`      |
| DuckStation| `DUCKSTATION_PATH`  |
| Flycast    | `FLYCAST_PATH`      |
| Lutris     | `LUTRIS_PATH`       |
| MAME       | `MAME_PATH`         |
| Mednafen   | `MEDNAFEN_PATH`     |
| melonDS    | `MELONDS_PATH`      |
| Mesen      | `MESEN_PATH`        |
| mGBA       | `MGBA_PATH`         |
| Mupen64Plus| `MUPEN64PLUS_PATH`  |
| Nestopia   | `NESTOPIA_PATH`     |
| PCSX2      | `PCSX2_PATH`        |
| PPSSPP     | `PPSSPP_PATH`       |
| RetroArch  | `RETROARCH_PATH`    |
| RPCS3      | `RPCS3_PATH`        |
| SameBoy    | `SAMEBOY_PATH`      |
| ScummVM    | `SCUMMVM_PATH`      |
| shadPS4    | `SHADPS4_PATH`      |
| Steam      | `STEAM_PATH`        |
| Torzu      | `TORZU_PATH`        |
| Vita3K     | `VITA3K_PATH`       |
| Xemu       | `XEMU_PATH`         |
| Xenia      | `XENIA_PATH`        |
| Yuzu       | `YUZU_PATH`         |

For RetroArch, point the path at the config directory (the one containing `retroarch.cfg`), not at the saves folder. Pandora reads the saves location from that file.

### Naming rules

- `<LAUNCHER>_PATH` (for example `MELONDS_PATH`) overrides one launcher's save location.
- `PANDORA_*_PATH` overrides a Pandora-wide path:
  - `PANDORA_CONFIG_PATH`: the config file (see the top of this page).
  - `PANDORA_BACKUP_PATH`: the backup folder, overriding `paths.backup_dir`.
- `STEAM_LIBRARY_PATH` adds one extra Steam library to scan.
- `PANDORA_PASSWORD` supplies the encryption password. It is a secret, not a path.

Older names still work as fallbacks: `PANDORA_CONFIG`, `PANDORA_BACKUP_DIR`, and `STEAM_LIBRARY`. If both names are set, the newer one wins.

Environment variables named after upstream tools (such as `MEDNAFEN_HOME` or `SCUMMVM_SAVEPATH`) are not read. Use the Pandora names above.

## Title database

GameCube and Wii titles (used by Dolphin) can come from GameTDB's `wiitdb.xml`. Download it from <https://www.gametdb.com/wiitdb.zip>, unzip `wiitdb.xml`, and place it next to `config.toml`. Pandora reads it when you list Dolphin saves, and does not ship or redistribute it. `pandora config` shows whether it was found and where Pandora looks for it. Keys in `titles.toml` for Dolphin (`dolphin:<code>`) take priority over GameTDB.
Launchers that use technical IDs (Yuzu, Citron, Torzu, Steam, and Dolphin) can display friendly game names if you provide a title database. Names are looked up with the launcher's key: Steam app IDs use `steam:<id>`, and Dolphin game codes use `dolphin:<code>` (for example `dolphin:gzle`).

Create `titles.toml` or `titles.json` next to your `config.toml`:

```toml
[titles]
"yuzu:0100000000010000" = "The Legend of Zelda: Breath of the Wild"
"steam:1234560" = "Hades"
"dolphin:gzle" = "The Legend of Zelda: The Wind Waker"
```

Keys are lowercase: `<launcher>:<id>`.
