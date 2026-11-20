# pandora-cli

The command line for [Pandora](https://codeberg.org/BarryLabs/pandora), a game save manager.

Pandora finds the save files of your games and backs them up. Backups can be
locked with a password, checked with a checksum, restored onto another
machine, and cleaned up automatically.

## Install

```sh
cargo install pandora-cli
```

For a smaller build, without the terminal libraries:

```sh
cargo install pandora-cli --no-default-features
```

Prefer a ready-made binary? Download it from the
[releases page](https://codeberg.org/BarryLabs/pandora/releases).

## Use

```sh
pandora list                       # what was found
pandora backup steam               # back up every Steam game
pandora backup steam "Hades"       # back up one game
pandora backups steam              # what is backed up
pandora restore steam "Hades" --force
pandora status                     # a summary
```

Anything that prints a list can print JSON instead, so Pandora can be used
from a script.

## Documentation

<https://codeberg.org/BarryLabs/pandora/src/branch/main/docs/usage.md>

## License

GPL-3.0-or-later.
