# Configure

Pandora works out where your saves are on its own. You only need the settings
file when it gets something wrong, or when you want to change how backups work.

## The settings file

It lives at:

| | |
|---|---|
| Linux | `~/.config/pandora/config.toml` |
| macOS | `~/Library/Application Support/pandora/config.toml` |
| Windows | `%APPDATA%\pandora\config.toml` |
| The BSDs | `~/.config/pandora/config.toml` |

Run `pandora config` to see the path on your machine, and `pandora init` to write
a starter file.

## An example

```toml
# Where the saves are, if Pandora cannot find them on its own.
[paths]
steam = "/home/me/.local/share/Steam"
xemu = "/home/me/games/xemu"
backup_dir = "/home/me/backups/pandora"

# How backups are made.
[backup]
compression_level = 6
pre_restore_backup = true
retention_count = 5
exclude_patterns = ["*.tmp", "cache"]
default_encrypt = false
keep_plaintext = false
steam_mode = "saves"

# How strong the password protection is.
[encryption]
argon_memory = 65536
argon_iterations = 3

# How the terminal interface looks and behaves.
[ui]
theme = "pastel"
assume = false
```

Every setting is optional. Leave out what you do not need.

## `[saves]`

Sometimes a game keeps its saves somewhere Pandora does not look. The `saves`
setting says where they are.

| Setting | What it does |
|---------|--------------|
| `saves` | A folder of saves, for each game that needs one |

The key is the launcher and the name of the game, such as
`lutris:Escape from Tarkov`:

```toml
[saves]
"lutris:Escape from Tarkov" = "/home/me/Games/tarkov/drive_c/users/steamuser/AppData/LocalLow/Battlestate Games/Escape from Tarkov"
```

A setting like this does two things. It points Pandora at the saves of a game
it already found, and it adds a game it knows nothing about, so a game that is
not installed can still be restored.

The setting can be changed from the command line as well:

```sh
pandora config set "saves.lutris:Escape from Tarkov" "/home/me/Games/tarkov/..."
```

## `[paths]`

Each launcher has its own setting, named after it: `steam`, `retroarch`,
`dolphin`, `cemu`, `yuzu`, and so on. Point it at the folder that holds the
saves.

`backup_dir` is where the backups go.

There is a quicker way for one launcher: an environment variable named after
it, such as `STEAM_PATH` or `RETROARCH_PATH`.

## `[backup]`

| Setting | Default | What it does |
|---------|---------|--------------|
| `compression_level` | `6` | How hard the archive is squeezed, from `1` (fastest) to `9` (smallest). `0` stores the files as they are. Lower values are much faster for a little more space |
| `pre_restore_backup` | `true` | Keep a copy of your saves before a restore overwrites them |
| `retention_count` | none | How many backups to keep. `pandora prune` removes the rest. Without this, `pandora prune` does nothing |
| `exclude_patterns` | `[]` | Files to leave out of backups |

`default_encrypt` and `keep_plaintext` are the defaults for every backup. The
`--encrypt` and `--keep-plaintext` flags of `pandora backup` turn them on for
one run. The unlocked copy is only kept when the backup is locked, so
`keep_plaintext` does nothing on its own.
| `default_encrypt` | `false` | Lock every backup with a password |
| `keep_plaintext` | `false` | Keep the unlocked copy of a locked backup |
| `steam_mode` | `"saves"` | What to back up for Steam. `"saves"` or `"installs"` |

### Exclude patterns

A pattern without wildcards matches any path containing that text. A pattern
with `*` or `?` is a glob: `*` matches any run of characters, `?` matches
exactly one.

Patterns are matched against the path *inside* the save folder, so a pattern
never matches a parent folder by accident. Excluding a folder also excludes
everything inside it.

```toml
exclude_patterns = ["*.tmp", "cache", "log?.txt"]
```

## `[encryption]`

| Setting | Default | What it does |
|---------|---------|--------------|
| `argon_memory` | `65536` | Memory used to derive the key, in KiB |
| `argon_iterations` | `3` | How many times to repeat the work |

Higher numbers make the password harder to guess, and backups slower to make.
The values are stored inside each backup, so changing them does not stop you
reading older backups.

## `[ui]`

| Setting | Default | What it does |
|---------|---------|--------------|
| `theme` | `"pastel"` | The colours. Also `"dracula"` or `"catppuccin-mocha"` |
| `assume` | `false` | Skip the confirmation before restoring |
| `no_color` | `false` | Do not use colour in the terminal interface |
| `last_launcher` | none | The launcher the terminal interface opens at |
| `last_game` | none | The game the terminal interface opens at |

`last_launcher` and `last_game` are written by the terminal interface, so
there is no need to set them by hand.

## Giving games nicer names

Some launchers call their games by ID instead of by name. Pandora can use a
file you write to fix that.

Put `titles.toml` or `titles.json` next to your settings file:

```toml
[titles]
"yuzu:0100000000010000" = "The Legend of Zelda: Breath of the Wild"
"steam:1234560" = "Hades"
"dolphin:gzle" = "The Legend of Zelda: The Wind Waker"
```

The key is the launcher, then the ID, in lower case. The same names can be
written from the command line, which is less fiddly than editing the file by
hand:

```sh
pandora titles set "switch:0400486024dec000" "The Legend of Zelda: Ocarina of Time"
pandora titles list
pandora titles unset "switch:0400486024dec000"
```

A Switch game can be named once for every Switch emulator, which all read the
same title IDs, by giving the name to `switch` instead of to `yuzu`, `citron`,
`torzu` or `eden`. A name given to one launcher still wins over the family's.

A whole title database can be read in with `pandora titles import`, such as
`US.en.json` from <https://github.com/blawar/titledb>, which would otherwise
take a name for every game by hand. GameTDB cannot name a Switch save, because
its Switch database is keyed by the game's cartridge code rather than its
title ID.

## GameCube and Wii names

Pandora can also read names from GameTDB. Download `wiitdb.xml` from
<https://www.gametdb.com/wiitdb.zip> and put it next to your settings file.

Names you write in `titles.toml` win over GameTDB.

## Environment variables

| Variable | What it does |
|----------|--------------|
| `PANDORA_CONFIG_PATH` | Use this settings file instead of the usual one |
| `PANDORA_BACKUP_PATH` | Keep the backups here |
| `PANDORA_PASSWORD_FILE` | Read the password from the first line of this file instead of asking. The file must be private (mode `600`) and owned by you |
| `<LAUNCHER>_PATH` | Find this launcher's saves here |

For example, `STEAM_PATH` or `RETROARCH_PATH`.
