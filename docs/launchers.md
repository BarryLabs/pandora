# Supported Launchers

Pandora can discover and back up saves for the following emulators and launchers.

| Launcher    | Platform(s)            | Save data discovered                                          |
|-------------|------------------------|-----------------------------------------------------------------|
| Azahar      | 3DS                    | `sdmc/Nintendo 3DS/**/data`                                     |
| Cemu        | Wii U                  | `mlc01/usr/save/<account>/<title_id>`                           |
| Citra       | 3DS                    | `sdmc/Nintendo 3DS/**/data`                                     |
| Citron      | Switch                 | `nand/user/save/<title_id>`                                     |
| Dolphin     | GameCube / Wii / GBA   | `GC/`, `Wii/title/`, `GBA/Saves/`                                |
| DuckStation | PS1                    | `memcards/`, `savestates/`, `bios/`, `settings.ini`             |
| Flycast     | Dreamcast / NAOMI      | `data/` contents                                                |
| melonDS     | DS / DSi               | firmware, NAND, savestates, cheats, config                     |
| mGBA        | GBA                    | `states/`, `cheats/`, `saves/`, screenshots, config            |
| Mupen64Plus | N64                    | `save/`, `states/`, `cheats/`, screenshots, config             |
| PCSX2       | PS2                    | `memcards/*.ps2`, subfolder memory cards                        |
| PPSSPP      | PSP                    | `PSP/SAVEDATA/<game_id>`, savestates, system data               |
| RPCS3       | PS3                    | `dev_hdd0/home/<user>/savedata/<title_id>`                     |
| shadPS4     | PS4                    | `user/savedata/<serial>`                                        |
| Steam       | PC                     | libraries (`steamapps/common`) or saves/userdata (see below)   |
| Torzu       | Switch                 | `nand/user/save/<title_id>`                                     |
| Xemu        | Xbox                   | `eeprom.bin`, `xbox_hdd.qcow2`, `xemu.toml`                     |
| Xenia       | Xbox 360               | `content/<title_id>`, cache, config, patches                    |
| Yuzu        | Switch                 | `nand/user/save/<title_id>`                                     |

## Steam modes

Steam is special: it can operate in two modes, controlled by `backup.steam_mode`.

- `Saves` (default): backs up Steam user data (`userdata/<steamid>/<appid>`) and Proton prefixes (`steamapps/compatdata/<appid>/pfx/drive_c/users/**/My Documents`).
- `Installs`: backs up game installation directories found under `steamapps/common`.

Pandora reads `steamapps/libraryfolders.vdf` to discover additional Steam libraries without scanning the whole filesystem. You can also set `STEAM_LIBRARY` to force a library path.

## Notes

- Discovery falls back to default paths per platform if you do not set `paths.<launcher>` or the launcher-specific env var.
- For Switch-style launchers (Yuzu, Citron, Torzu), provide a `titles.toml`/`titles.json` to see friendly game names instead of raw IDs.
