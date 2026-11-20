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
| `-y`, `--yes` | Say yes to everything, so nothing asks |
| `--no-color` | Do not use colour |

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
| `-o`, `--output <path>` | Write the backup somewhere else |
| `-a`, `--all` | Every game, without asking |
| `--since <days>` | Only the games whose saves changed in the last few days |
| `--only-outdated` | Only the games that changed since their last backup |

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

Packs every backup into one file, so it can be moved to another machine, and
brings them back in.

```sh
pandora export ~/pandora-backups.zip
pandora import ~/pandora-backups.zip
```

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
avoid typing it in scripts, set it in the environment:

```sh
export PANDORA_PASSWORD="your password"
```

This is convenient but not very safe, because it stays in your shell history
and can be seen by other programs. On a shared machine, type it in instead.
