# Interactive TUI

The TUI is a keyboard-driven interface over the same operations as the CLI.

## Launch

```bash
pandora tui
```

## Controls

| Key | Action |
|-----|--------|
| `↑` / `↓` or `j` / `k` | Navigate lists |
| `t` | Switch color theme (saved to the config file) |
| `Enter` | Select item / confirm popup |
| `Esc` | Go back / cancel popup / quit |
| `q` | Quit (any screen) |
| `b` or `Backspace` | Go back from the action screen |
| `1` / `2` / `3` | Quick-select backup / restore latest / browse backups |

## Flow

1. Choose a launcher from the list.
2. Choose a game.
3. Choose an action:
   - **Backup**: optionally password-protect the archive.
   - **Restore Latest**: restore the most recent backup.
   - **Browse Backups**: pick a specific backup to restore.
4. Follow any prompts that appear (e.g. encryption password `y/n`, password entry).

The TUI only shows launchers that actually have detected save data on this machine.
