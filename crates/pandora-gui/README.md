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

## Running it from the source

```sh
cargo run --release -p pandora-gui
```

## How it stays out of the way

The window is asleep when nothing is happening. A frame is only asked for when
the user does something, or when an animation is on the move.

That is two things working together:

- `eframe` runs the event loop *on demand*, so the process sleeps until
  something happens.
- The app asks for another frame only while an animation is moving. See
  `anim.rs`, which is where the animation helper lives.

The result, measured on a desktop: **nothing** at all is used while the window
is waiting, and about one percent of one core while something is animating.

Work that takes a while, like looking for saves, happens on another thread and
comes back through a channel.

## Documentation

<https://codeberg.org/BarryLabs/pandora/src/branch/main/docs/gui.md>

## License

GPL-3.0-or-later.
