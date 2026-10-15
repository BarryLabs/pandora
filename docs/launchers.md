# Supported Launchers

Pandora can discover and back up saves for the following emulators and launchers.

| Launcher    | Platform(s)            | Save data discovered                                          |
|-------------|------------------------|-----------------------------------------------------------------|
| ares        | Multi-system           | save files in the saves folder set in ares (see below)          |
| Azahar      | 3DS                    | `sdmc/Nintendo 3DS/**/data`                                     |
| Cemu        | Wii U                  | `mlc01/usr/save/<account>/<title_id>`                           |
| Citra       | 3DS                    | `sdmc/Nintendo 3DS/**/data`                                     |
| Citron      | Switch                 | `nand/user/save/<title_id>`                                     |
| Dolphin     | GameCube / Wii / GBA   | each GameCube save (`.gci` in card folders), each Wii title, each GBA save |
| DuckStation | PS1                    | `memcards/`, `savestates/`, `bios/`, `settings.ini`             |
| Flycast     | Dreamcast / NAOMI      | `data/` contents                                                |
| Lutris      | Linux (Wine games)     | whole Wine prefix (`game.prefix` in each `games/*.yml`)        |
| MAME        | Arcade                 | `nvram/<machine>/`, `nvram/<machine>.nv` (see below)            |
| Mednafen    | Multi-system           | save files in `sav/` (base directory `~/.mednafen`)             |
| melonDS     | DS / DSi               | firmware, NAND, savestates, cheats, config                     |
| Mesen       | NES / SNES / GB / more | `Saves/<rom>.<ext>` in the Mesen2 home folder (see below)      |
| mGBA        | GBA                    | `states/`, `cheats/`, `saves/`, screenshots, config            |
| Mupen64Plus | N64                    | `save/`, `states/`, `cheats/`, screenshots, config             |
| Nestopia    | NES                    | `<game>.sav` in a save folder you choose (see below)           |
| PCSX2       | PS2                    | `memcards/*.ps2`, subfolder memory cards                        |
| PPSSPP      | PSP                    | `PSP/SAVEDATA/<game_id>`, savestates, system data               |
| RetroArch   | Multi-system (per core) | `saves/` or `savefile_directory`, optionally sorted into core folders |
| RPCS3       | PS3                    | `dev_hdd0/home/<user>/savedata/<title_id>`                     |
| SameBoy     | Game Boy / GBC        | `<rom>.sav` beside each ROM, found by scanning a ROM folder (see below) |
| ScummVM     | Adventure games        | `<target>.NNN` save slots in `$XDG_DATA_HOME/scummvm/saves`    |
| shadPS4     | PS4                    | `user/savedata/<serial>`                                        |
| Steam       | PC                     | libraries (`steamapps/common`) or saves/userdata (see below)   |
| Torzu       | Switch                 | `nand/user/save/<title_id>`                                     |
| Vita3K      | PS Vita                | `ux0/user/<user_id>/savedata/<title_id>`                        |
| Xemu        | Xbox                   | `eeprom.bin`, `xbox_hdd.qcow2`, `xemu.toml`                     |
| Xenia       | Xbox 360               | `content/<title_id>`, cache, config, patches                    |
| Yuzu        | Switch                 | `nand/user/save/<title_id>`                                     |

## ares

By default ares keeps each save next to its game's ROM. Pandora only reads a dedicated saves folder, so set one in ares (Settings, then Paths, then Saves) and point `paths.ares` or `ARES_PATH` at it. Without that, ares has nothing for Pandora to find.

## MAME

MAME stores NVRAM (battery-backed memory) for each machine, under `nvram/`. Each machine folder or `.nv` file is one entry.

MAME's `nvram` location depends on where it runs, or on `mame.ini`. Pandora checks `~/.mame`, which is a common convention, not a MAME default. For any other location, set `paths.mame` or `MAME_PATH` to the folder that contains `nvram/`. If you changed `nvram_directory` in `mame.ini`, Pandora will not find those files.

## Vita3K

Vita3K's saves are in its virtual `ux0` drive. The default root is Vita3K's preferences folder, `Vita3K/Vita3K` under the platform data directory (`%APPDATA%` on Windows). Portable installs keep `ux0` under `portable/fs`, so set `paths.vita3k` or `VITA3K_PATH` for those. Saves for user IDs other than `00` are labelled with the user ID.

## Mesen

This launcher reads Mesen2, the current Mesen. Battery saves are written as `<rom name><extension>` (for example `Zelda.srm`) into `Saves/` inside Mesen2's home folder: `~/.config/Mesen2` on Linux and `Documents/Mesen2` on Windows. Each save file is one entry. Save states are not included.

If you moved the save folder inside Mesen2's settings, set `paths.mesen` or `MESEN_PATH` to the folder that contains the saves.

## Nestopia

Nestopia has no default save folder that Pandora can find. Its Windows build writes `<game name>.sav` into a `save` folder beside the application by default. Set `paths.nestopia` or `NESTOPIA_PATH` to that folder. Each save file is one entry.

## SameBoy

SameBoy writes each battery save beside its ROM as `<rom>.sav`. It has no save folder, so Pandora scans a ROM library instead.

Set `paths.sameboy` or `SAMEBOY_PATH` to the folder that holds your ROMs. A `.sav` file is listed only if a `.gb` or `.gbc` ROM with the same name sits beside it. Each save is named by its path inside the library, for example `Pokemon/red.sav`. The scan goes up to eight folders deep.

## Lutris

Lutris (Linux only) keeps one YAML file per game in `<config>/lutris/games/`. For Wine games, `game.prefix` names the prefix, and Pandora backs up the whole prefix. The prefix contains the game's saves, its registry, and the game itself.

- **Restoring replaces the whole prefix.** Files created after the backup are removed. This is what makes the restore exact, but it means a prefix can be large, and restoring needs free space for one extra copy.
- **Shared prefixes** (several games in one prefix) produce one entry, named after the first game in file order. Backing up or restoring it affects all of those games.
- **Native games** (no prefix) are skipped, because their saves live wherever each game puts them.
- The config directory is `~/.config/lutris`. Flatpak installs (`net.lutris.Lutris`) are detected too.

## RetroArch

RetroArch keeps saves in one folder for all cores. Pandora reads `retroarch.cfg` to find that folder:

- `savefile_directory = "default"` (or no setting) means `<config dir>/saves`.
- An absolute `savefile_directory` is used as written. A relative one is taken relative to the config directory.

Each save file is one entry. If RetroArch is set to sort saves into core folders (`sort_savefiles_enable`), the core name is added to the entry, for example `Pokemon Red.sav [Gambatte]`. Save states are not included.

The config directory is `~/.config/retroarch` on Linux, `%APPDATA%\RetroArch` on Windows, and `~/Library/Application Support/RetroArch` on macOS (untested). Flatpak installs are also detected. Set `paths.retroarch` or `RETROARCH_PATH` to point at a different directory.

## Platform support

Linux and Windows discovery paths are tested. macOS paths are marked `UNTESTED` in the source and have not been run on a Mac.

## Steam modes

Steam is special: it can operate in two modes, controlled by `backup.steam_mode`.

- `Saves` (default): backs up Steam user data (`userdata/<steamid>/<appid>`) and Proton prefixes (`steamapps/compatdata/<appid>/pfx/drive_c/users/**/My Documents`).
- `Installs`: backs up game installation directories found under `steamapps/common`.

In `Saves` mode, each entry is named after the game. The name comes from the game's `appmanifest_<appid>.acf` in any Steam library (the Steam root and every library in `libraryfolders.vdf`), then from the title database (`steam:<appid>`), and otherwise falls back to `App <appid>`. Entries are labelled `(Steam data)`, `(Proton documents)`, or `(Wine prefix)`. If two apps share a name, the app ID is added to both. Backups made under the older `Steam_<appid>`, `Proton_<appid>`, and `ProtonPrefix_<appid>` names are stored in folders with those names, so rename them to match the new names to see them in `pandora backups`.

Pandora reads `steamapps/libraryfolders.vdf` to discover additional Steam libraries without scanning the whole filesystem. You can also set `STEAM_LIBRARY_PATH` to add a library path.

## Notes

- Dolphin lists one entry per GameCube game on each memory card. Its name comes from GameTDB's `wiitdb.xml`, placed next to `config.toml` (see the title database section), or from a `dolphin:<code>` entry in `titles.toml`. Without either, the four-letter game code is shown. Several discs and fan games reuse one code, so a code maps to its base game. Save names do not change which entry a save belongs to. Its backup covers only that game's `.gci` files. Restore writes those files back and leaves the rest of the card alone, including other games and any save files created since the backup. Mods and hacks that reuse the base game's code are part of the same entry. Wii titles are named by their game code (for example `RSBE`), or by the title database entry `dolphin:<code>`.
- Discovery falls back to default paths per platform if you do not set `paths.<launcher>` or the launcher-specific env var.
- For Switch-style launchers (Yuzu, Citron, Torzu), provide a `titles.toml`/`titles.json` to see friendly game names instead of raw IDs.
- Azahar also reads the folder used by its predecessor, Lime3DS (`lime3ds-emu`), so existing Lime3DS saves are found without a separate launcher.
- Launcher names on the command line are lowercase and match the names in this document, for example `pandora backup melonds` or `pandora backup retroarch`.
