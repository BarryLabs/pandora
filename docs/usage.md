# Use

Everything Pandora can do, in one place.

```sh
pandora <command> [options]
```

Run `pandora --help` to see the commands, and `pandora <command> --help` for the
options of one command.

## The options that apply to everything

| Option | What it does |
|--------|--------------|
| `--config <path>` | Use a different settings file |
| `--backup-dir <path>` | Keep the backups here |
| `-y`, `--yes` | Say yes to prompts, such as restoring or picking the first game |
| `--no-color` | Do not use colour |

`pandora-tui` and `pandora-gui` take `--config` and `--backup-dir` too, so a
portable settings file or a different backup folder works in every interface.
`pandora-tui` also takes `--no-color`.

## The commands

### `pandora list [launcher]`

Shows what Pandora found.

```sh
pandora list              # every launcher, and where its saves are
pandora list steam        # every Steam game with saves
```

### `pandora backup <launcher> [game]`

Makes a backup.

```sh
pandora backup steam "Hades"            # one game
pandora backup steam                    # asks which game
pandora backup steam --all              # every game, without asking
pandora backup steam --all --only-outdated  # only the games that changed
pandora backup steam --all --since 7d   # only the games changed this week
```

| Option | What it does |
|---------|--------------|
| `-e`, `--encrypt` | Lock the backup with a password |
| `-k`, `--keep-plaintext` | Keep the unlocked copy too. Only for a locked backup |
| `-o`, `--output <path>` | Write the backup somewhere else; with `--all`, name a folder |
| `-a`, `--all` | Every game, without asking |
| `--since <days>` | Only back up games whose saves changed in the last few days |
| `--only-outdated` | Only the games that changed since their last backup |

`--since` and `--only-outdated` work for one game as well as for `--all`, and
look at the files inside a save folder rather than just the folder itself.

Every backup is named after the time it was made, so `20240115_120000` is the
one from the fifteenth of January. If two backups are made in the same second,
the second one gets a number added, so neither is lost.

### `pandora backups <launcher> [game]`

Lists the backups of a game, or of every game of a launcher.

```sh
pandora backups steam
pandora backups steam "Hades"
```

### `pandora restore <launcher> <game> [backup_id]`

Puts a backup back.

```sh
pandora restore steam "Hades"                     # the newest backup
pandora restore steam "Hades" 20240115_120000     # a specific one
pandora restore steam "Hades" --dry-run           # show what would happen
pandora restore steam "Hades" --to ~/saves        # put it somewhere else
```

| Option | What it does |
|---------|--------------|
| `-f`, `--force` | Do it without asking |
| `--dry-run` | Show what would happen, and change nothing |
| `--decrypt` | The backup is locked with a password |
| `--to <path>` | Put the saves here, instead of where they belong |

Pandora always keeps a copy of your current saves before it overwrites them, so
a restore you did not mean to do can be undone.

The game does not have to be installed. Every backup says where its saves
were, so a backup can be put back on a new machine.

### `pandora delete <launcher> <game> <backup_id>`

Removes one backup.

```sh
pandora delete steam "Hades" 20240115_120000
```

### `pandora prune [launcher] [game]`

Removes old backups, keeping the newest few.

How many to keep is set by `retention_count` in the settings file.

```sh
pandora prune                    # everything
pandora prune steam "Hades"      # one game
pandora prune --dry-run          # show what would go, and remove nothing
```

Backups of games that are no longer installed are pruned too.

### `pandora verify [launcher] [game]`

Checks every backup against its checksum, without changing anything.

```sh
pandora verify                   # every backup
pandora verify steam "Hades"     # one game
```

The exit code is `3` when a backup is broken, so a script can react.

Checksums are stored next to the backup, so they detect accidental corruption
but do not prove that a plaintext backup has not been deliberately changed.
An encrypted backup is authenticated by its encryption format and provides a
stronger integrity guarantee.

### `pandora diff <launcher> <game>`

Shows what changed since the last backup.

```sh
pandora diff steam "Hades"
```

```
steam / Hades
  ~ remote/saves/1.dat (changed)
  + remote/saves/2.dat (new)
  - remote/saves/3.dat (gone)
```

The comparison is by name and size. The files are not read, so it stays quick
even for a large save folder, and it gives the same answer on a machine in
another time zone.

### `pandora export <file>` and `pandora import <file>`

Packs every backup into one locked file, so it can be moved to another
machine by any means: a USB stick, a sync folder, a file server.

```sh
pandora export ~/pandora-backups.pndr
pandora import ~/pandora-backups.pndr
```

The pack is locked with a password, asked for and confirmed when the pack is
written, and asked for when it is opened. Because the file itself is locked,
the names of your games and the layout of the backup folder are not readable
by whatever holds it, so a syncing service only ever stores ciphertext. The
archive is written straight into the encryption, so the plaintext never sits
on disk and the pack is never held in memory.

A pack that has been cut short or altered is refused when it is opened, rather
than imported in part. A pack written by an older Pandora was a plain zip; it
still imports here, with no password.

Files that are already there are left alone when importing.

Pandora limits the size of an archive it will extract: an archive may contain
at most 100,000 entries, a single entry may expand to at most 4 GiB, and the
whole archive may expand to at most 16 GiB. These limits reduce the risk that
a malicious or damaged backup fills the disk.

A save directory may itself be a symlink, and Pandora follows it. Symlinks inside
the save directory are included when their target remains inside the same
backup root. A symlink that points outside the root is skipped, and Pandora
prints a warning naming the path that was left out.

### `pandora status`

A quick summary of your games, your backups, and which saves have changed since
the last backup.

### `pandora config`

Shows where the settings file is and what is in it.

```sh
pandora config          # the path and a summary
pandora config --show   # the whole file
```

Settings can also be changed without opening an editor:

```sh
pandora config set backup.retention_count 5
pandora config get backup.retention_count
pandora config unset backup.retention_count
```

The name is the path to the setting, such as `backup.retention_count` or
`paths.steam`. The value is read as a TOML value, so `5`, `true` and
`"somewhere"` all work.

### `pandora titles`

Gives games their names, instead of the IDs some launchers call them by.

```sh
pandora titles set "switch:0400486024dec000" "The Legend of Zelda: Ocarina of Time"
pandora titles list           # every name that is known
pandora titles list -f json   # the same, as JSON
pandora titles unset "switch:0400486024dec000"
pandora titles import US.en.json   # a title database made by another program
```

The key is a launcher and an ID, such as `eden:0400486024dec000`, or a family
of launchers that read the same IDs, such as `switch`, which names a Switch
game in `yuzu`, `citron`, `torzu` and `eden` at once. The names are kept in
`titles.toml` beside the settings file.

A whole database can be read in one go, instead of naming games one at a time.
The Switch title database (`US.en.json`, or the file of another region and
language, from <https://github.com/blawar/titledb>) holds an ID and a name for
every game, and is read into `switch` names:

```sh
curl -LO https://raw.githubusercontent.com/blawar/titledb/master/US.en.json
pandora titles import US.en.json
```

The file is read once, entry by entry, so even a large database is imported
without loading it into memory. Names that are already set are kept, unless
`--overwrite` is given. `--launcher <launcher>` gives the names to one
launcher instead of to `switch`.

A file in Pandora's own shape (`{"titles": {...}}`) is imported as it is,
keeping the launchers its keys name.

### `pandora init`

Writes a starter settings file, so you have something to edit.

## For scripts

The commands that print lists can print JSON instead:

```sh
pandora list steam --format json
pandora backups steam --format json
pandora status --format json
pandora prune --dry-run --format json
pandora verify --format json
pandora diff steam "Hades" --format json
```

`--quiet` hides the extra messages, so the output is only the data.

The exit codes are:

| Code | What it means |
|------|---------------|
| `0` | Everything went well |
| `1` | Something went wrong |
| `2` | Something was not found |
| `3` | A backup is broken |

## Passwords

When a backup is locked, Pandora asks for the password when it needs it. To
avoid typing it in scripts, put it in a file only you can read and point
Pandora at the file:

```sh
umask 077
printf '%s\n' 'your password' > ~/.config/pandora/password
export PANDORA_PASSWORD_FILE="$HOME/.config/pandora/password"
```

The first line of the file is the password, without the line ending, so a
password may start or end with a space. Pandora refuses a file that other
users can read, that is a symbolic link, or that is not owned by you.

Pandora does not read passwords from ordinary environment variables such as
`PANDORA_PASSWORD`. Those are readable by other processes of the same user on
Linux, are inherited by every child process, and get copied into crash dumps.
Only the *path* is put in the environment, never the secret itself.
