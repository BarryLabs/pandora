# Pandora

<div align="center">

![Pandora](assets/logo.png "Pandora")

**Keep your game saves safe. Move them anywhere.**

![TUI Demonstration](assets/tui-demo.gif)

![GUI Demonstration](assets/gui-demo.mp4)

</div>

Pandora finds the save files of your games and puts them somewhere safe. Then
you can move to a new computer, lend a friend your laptop, or just sleep at
night knowing your progress is not one bad disk away from gone.

- **Nothing gets lost.** Every backup is checked, and every restore is undoable.
- **One place for your saves.** Pandora backs up the save paths it discovers;
  coverage of screenshots, mods, cheats and settings varies by launcher and
  is still being expanded.
- **Passwords if you want them.** Lock a backup with a password so nobody else
  can read it.
- **Cross-platform.** Pandora supports Linux, macOS, Windows and the BSDs.
  Launcher discovery and save locations vary by platform; check what it finds
  with `pandora list` before relying on a backup.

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

Pandora reads the saves of 31 launchers and emulators, including Steam,
RetroArch, Dolphin, Cemu, Yuzu, PCSX2, RPCS3, Lutris, Bottles, MAME and more.
The full list is in [docs/launchers.md](docs/launchers.md).

## How it works

Backups are plain ZIP archives with a small JSON manifest inside, and locked
backups are those archives encrypted with ChaCha20-Poly1305. The format is
written down in [docs/format.md](docs/format.md), so you can read a backup
without Pandora, and so it can be checked when it changes.

## License

GPL-3.0-or-later.
