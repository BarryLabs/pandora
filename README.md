# Pandora

<div align="center">

![Pandora](assets/logo.png "Pandora")

**Keep your game saves safe. Move them anywhere.**

</div>

Pandora finds the save files of your games and puts them somewhere safe. Then
you can move to a new computer, lend a friend your laptop, or just sleep at
night knowing your progress is not one bad disk away from gone.

- **Nothing gets lost.** Every backup is checked, and every restore is undoable.
- **Everything in one place.** Saves, screenshots, mods, cheats and settings, all
  backed up the same way.
- **Passwords if you want them.** Lock a backup with a password so nobody else
  can read it.
- **Works everywhere.** Linux, macOS, Windows and the BSDs. Some emulators
  keep their saves in different places on different systems, so Pandora looks
  in all of them.

## Get it

```sh
cargo install pandora-cli      # the command line
cargo install pandora-tui      # the terminal interface
cargo install pandora-gui      # the graphical interface
```

Or download a ready-made binary from the
[releases page](https://codeberg.org/BarryLabs/pandora/releases).

## Use it

```sh
pandora list                   # what Pandora found
pandora backup steam           # back up every Steam game
pandora backups steam          # what is backed up
pandora restore steam "Hades" --force
pandora status                 # a summary
```

Every command that prints a list can print JSON instead, so you can use Pandora
from a script.

## What it knows

Pandora reads the saves of 30 launchers and emulators, including Steam, RetroArch,
Dolphin, Cemu, Yuzu, PCSX2, RPCS3, Lutris, Bottles, MAME and more. The full
list is in
[docs/launchers.md](docs/launchers.md).

## Read more

| | |
|---|---|
| [Install](docs/installation.md) | Getting it on your machine |
| [Use](docs/usage.md) | Every command, explained |
| [Configure](docs/configuration.md) | The settings file |
| [Terminal interface](docs/tui.md) | The keyboard-driven version |
| [Develop](docs/development.md) | Working on Pandora itself |
| [Releasing](docs/versioning.md) | How a release is made |
| [Changelog](docs/CHANGELOG.md) | What changed |

## License

GPL-3.0-or-later.
