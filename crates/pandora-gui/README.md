# pandora-gui

The graphical interface for [Pandora](https://codeberg.org/BarryLabs/pandora), a
game save manager.

The window shows the games Pandora found and can back up or restore the
selected game. It is still an early interface: backup history, deletion, and
verification are not yet available in the GUI.

## Install

```sh
cargo install pandora-gui
```

Prefer a ready-made binary? Download it from the
[releases page](https://codeberg.org/BarryLabs/pandora/releases).

## Running it from the source

```sh
cargo run --release -p pandora-gui
```

## How it stays out of the way

The window sleeps when nothing is happening. It only draws a frame when you do
something, or while an animation is moving. Looking for saves runs on another
thread and comes back when it is done, so the window never freezes.

## Documentation

<https://codeberg.org/BarryLabs/pandora/src/branch/main/docs/gui.md>

## License

GPL-3.0-or-later.
