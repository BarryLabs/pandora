# CLI Usage

## Global behavior

All commands load the config file automatically and operate on the configured `backup_dir` unless you override it.

## Commands

### `pandora init`

Create an example config file if one does not already exist.

### `pandora list [launcher]`

List detected save sources.

```bash
pandora list                   # all launchers with valid paths
pandora list yuzu            # individual games/saves for one launcher
pandora list yuzu --format json
pandora list --quiet
```

### `pandora backup <launcher> [game]`

Back up a game's saves.

```bash
pandora backup yuzu
pandora backup yuzu "Breath of the Wild [0100000000010000]"
pandora backup yuzu 0100000000010000   # raw title ID works if no title DB entry maps it
pandora backup yuzu --all
pandora backup yuzu --output /path/to/archive.zip
pandora backup yuzu --encrypt
pandora backup yuzu --encrypt --keep-plaintext
```

When no game name is given and stdout is a terminal, Pandora lists the available games and prompts you.

### `pandora restore <launcher> <game> [backup_id]`

Restore a backup to the live save location.

```bash
pandora restore yuzu "Breath of the Wild [0100000000010000]"
pandora restore yuzu 0100000000010000  # raw title ID works if no title DB entry maps it
pandora restore yuzu 0100000000010000 20240115_120000
pandora restore yuzu 0100000000010000 --force
pandora restore yuzu 0100000000010000 --decrypt
pandora restore yuzu 0100000000010000 --dry-run
```

Restore always creates a pre-restore safety backup unless `backup.pre_restore_backup` is disabled.

### `pandora backups <launcher> [game]`

List existing backups with timestamps and sizes.

```bash
pandora backups yuzu
pandora backups yuzu --format json
```

### `pandora delete <launcher> <game> <backup_id>`

Delete a specific backup.

### `pandora prune [launcher] [game]`

Remove old backups, keeping the number configured by `backup.retention_count`.

```bash
pandora prune          # all games in all launchers
pandora prune yuzu     # all yuzu games
pandora prune yuzu 0100000000010000
pandora prune --dry-run
pandora prune --dry-run --format json
```

### `pandora config --show`

Print the active config path and contents.

### `pandora status`

Show how many games and backups were found, plus how many saves are newer than their latest backup.

```bash
pandora status
pandora status --format json
```

### `pandora tui`

Launch the interactive terminal UI. See [TUI](./tui.md).

## Output formats

`list`, `backups`, `status`, and `prune --dry-run` support `--format json` and `--quiet` for scripted use:

```bash
pandora list yuzu --format json | jq '.[].name'
pandora backups steam --format json --quiet
pandora status --format json | jq '.[] | select(.outdated > 0)'
```

## Encryption

Encrypted backups use ChaCha20-Poly1305 with a key derived from your password via Argon2id. A `.zip.enc` file is produced.

You can set `PANDORA_PASSWORD` to skip the interactive password prompt. Make sure it is non-empty.
