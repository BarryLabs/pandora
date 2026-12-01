# Launchers

Pandora can back up the saves of 31 launchers and emulators.

| Launcher | Games | Saves |
|----------|-------|-------|
| ares | Multi-system | The saves folder you set in ares |
| Azahar | 3DS | `sdmc/Nintendo 3DS/` |
| Bottles | Linux, Wine games | The save folders inside the bottle |
| Cemu | Wii U | `mlc01/usr/save/` |
| Citra | 3DS | `sdmc/Nintendo 3DS/` |
| Citron | Switch | `nand/user/save/` |
| Dolphin | GameCube, Wii, GBA | Each GameCube save, Wii title and GBA save |
| DuckStation | PS1 | Memory cards, save states, BIOS, settings |
| Eden | Switch, Switch 2 | `nand/user/save/` |
| Flycast | Dreamcast, NAOMI | The `data/` folder |
| Lutris | Linux, Wine games | The save folders inside the Wine prefix |
| MAME | Arcade | NVRAM, in `nvram/` |
| Mednafen | Multi-system | The `sav/` folder |
| melonDS | DS, DSi | Firmware, NAND, save states, cheats, settings |
| Mesen | NES, SNES, GB and more | Battery saves in `Saves/` |
| mGBA | GBA | Save states, cheats, saves, screenshots, settings |
| Mupen64Plus | N64 | Saves, save states, cheats, screenshots, settings |
| Nestopia | NES | `<game>.sav` in the save folder you choose |
| PCSX2 | PS2 | Memory cards |
| PPSSPP | PSP | `PSP/SAVEDATA/` |
| RetroArch | Multi-system | Saves for every core |
| RPCS3 | PS3 | `savedata/` |
| SameBoy | Game Boy, GBC | `<rom>.sav` beside each ROM |
| ScummVM | Adventure games | Save slots |
| shadPS4 | PS4 | `user/savedata/` |
| Steam | PC | Saves, or the installed games |
| Torzu | Switch | `nand/user/save/` |
| Vita3K | PS Vita | `ux0/user/` |
| Xemu | Xbox | `eeprom.bin`, the disk image, settings |
| Xenia | Xbox 360 | `content/` |
| Yuzu | Switch | `nand/user/save/` |

If your launcher is not here, you can still point Pandora at a folder by hand
and back it up as a whole.

## When Pandora cannot find the saves

Most launchers are found on their own. A few need to be pointed at the right
folder.

### ares

ares keeps each save next to its game's ROM by default. Pandora only reads a
separate saves folder, so set one in ares (Settings, then Paths, then Saves)
and point `paths.ares` at it.

### MAME

MAME's NVRAM lives in `nvram/`. Pandora looks in `~/.mame`, which is a common
habit rather than a MAME default. If you changed `nvram_directory` in
`mame.ini`, set `paths.mame` to the folder that holds `nvram/`.

### Eden

Eden's own folder is found on its own, and so are the folders of the forks
built from its sources, which keep the same layout under their own names:
`lichii` and `fritchii` beside `eden`.

A portable install keeps its data in a `user` folder beside the executable,
which Pandora has no way to guess: set `paths.eden`, or `EDEN_PATH`, to the
folder that holds `user`.

### Mesen

Pandora reads Mesen2. Its battery saves go in `Saves/` inside the Mesen2 home
folder: `~/.config/Mesen2` on Linux, `Documents/Mesen2` on Windows. If you moved
the save folder in Mesen2's settings, set `paths.mesen` to the folder that
holds the saves.

### Nestopia

Nestopia has no save folder Pandora can guess. Its Windows build writes
`<game name>.sav` into a `save` folder beside the application. Set
`paths.nestopia` to that folder.

### SameBoy

SameBoy has no save folder either, so Pandora scans a ROM library instead. Set
`paths.sameboy` to the folder that holds your ROMs. A `.sav` file is only
counted when a `.gb` or `.gbc` ROM with the same name sits beside it.

### Vita3K

Saves are in Vita3K's virtual `ux0` drive. The default root is the Vita3K
preferences folder (`Vita3K/Vita3K` under the platform data directory).
Portable installs keep `ux0` under `portable/fs`, so set `paths.vita3k` for
those.

Saves belonging to a user other than `00` are labelled with the user ID.

### RetroArch

Pandora reads the save folder that `retroarch.cfg` points at. If RetroArch
sorts saves into per-core folders, the core name is added to the entry, so two
cores with the same file name stay apart.

Save states are not included; they are in a different folder.

### Bottles

A bottle is a Wine prefix, and the prefix holds the game itself as well as the
saves. Pandora looks inside the bottle instead, in the same places it looks
for a Lutris game:

- `AppData/LocalLow`, where Unity and Unreal games keep their data,
- `AppData/Roaming`, where many games keep their settings,
- `Documents/My Games` and `Saved Games`, where the older ones keep their saves.

A bottle is usually named after the game in it, and a folder with that name
inside one of those places is treated as its saves.

### Lutris

A Lutris game is a Wine prefix, and the prefix holds the game itself as well as
the saves. Tarkov alone is over 80 GB, so backing up the whole prefix would be
pointless. Pandora looks inside the prefix instead, in the places Wine games
keep their saves:

- `AppData/LocalLow`, where Unity and Unreal games keep their data,
- `AppData/Roaming`, where many games keep their settings,
- `Documents/My Games` and `Saved Games`, where the older ones keep their saves.

A folder named after the game inside one of those places is treated as its
saves, and each one is a game of its own.

Games that come from a store, such as Steam, are left to the store's own
launcher, because that is where their saves are. Native games are skipped.

If a game keeps its saves somewhere else, tell Pandora where they are with the
`saves` setting:

```toml
[saves]
"lutris:Escape from Tarkov" = "/home/me/Games/tarkov/drive_c/users/steamuser/AppData/LocalLow/Battlestate Games/Escape from Tarkov"
```

Or from the command line:

```sh
pandora config set "saves.lutris:Escape from Tarkov" "/home/me/Games/tarkov/drive_c/users/steamuser/AppData/LocalLow/Battlestate Games/Escape from Tarkov"
```

## Steam

Steam can be backed up in two ways. Set `backup.steam_mode` in the settings
file:

| Mode | What it backs up |
|------|------------------|
| `saves` | The save data in `userdata`, and the Proton prefixes |
| `installs` | The installed games in `steamapps/common` |

In `saves` mode, one game can have several entries: the Steam data, the Proton
documents, and the Wine prefix are separate. When more than one Steam account
uses the same install, the account ID is added to the name.

Steam libraries in other places are found through `libraryfolders.vdf`, and
Pandora also looks in the usual places on Linux, such as `/mnt` and `/media`.

## Platform support

Every launcher looks in the usual places on every system: the data folder on
Linux and the BSDs, `~/Library/Application Support` on macOS, and `%APPDATA%`
on Windows. The code for all of them is checked on every build, so nothing is
left in a Linux-only corner.

The folders on macOS were written without a Mac to test on, so they may need
correcting. Set the path in the settings file if a launcher looks in the wrong
place.

## Not sure?

Run `pandora list`. It shows every launcher it found and where the saves are.
