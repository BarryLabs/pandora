# Changelog

## 0.8.3

### Changed

- **An exported pack is one locked file.** `pandora export` used to write a
  plain zip of the backup folder, so every game name and every path in it was
  readable by whatever held the file — a sync folder, a file server, a stick
  left in a drawer. The pack is now a locked file in the same format as an
  encrypted backup, so the outside is all ciphertext and the names are only
  readable once the pack is opened with its password. A pack that has been cut
  short or changed fails to open, which is checked without a sidecar file.
- **The pack is written straight into the encryption.** The archive goes into
  the encrypted stream as it is built, so the plaintext never exists on disk
  and the pack is never held in memory, however large the backup folder is.
- **Packs written before this still import.** A plain zip pack is read as one,
  with no password, so nothing that was exported earlier is stranded.

### Fixed

- **Looking for saves looks at each game once, not twice.** A game's save
  folder was walked once for its size and again for its age, and its backups
  were listed once for the interface and again to tell what changed. Both
  now come from one look at the disk, so `pandora status` and the two
  interfaces answer sooner on a machine with many games.
- **The graphical interface backs up everything without searching the disk
  again for every game.** It looked each game up before backing it up, which
  repeated the whole search once per game; it now backs up the games the
  scan already found. Checking backups reuses the file it just listed instead
  of looking for it a second time.
- **The terminal and graphical interfaces take `--config` and `--backup-dir`,
  like the command line tool**, and the terminal interface takes `--no-color`.
- **Groundwork for remote storage.** `pandora_core::storage` stores encrypted
  backups as opaque objects behind a `Backend` trait, with a local
  implementation and a "new machine" recovery test; no cloud service is
  connected yet.
- **Both interfaces were tuned for clarity and speed.** The terminal interface
  now starts search only when you press `/`, so `q` and the other shortcuts
  keep working; refreshing the dashboard cannot interrupt a running backup,
  passwords are wiped as soon as they are used, and encrypting every game asks
  for the password in the interface. Its text uses readable contrast in every
  theme, width-aware alignment for wide characters, and an event-driven loop
  that sleeps when nothing is happening. The graphical interface uses shared
  spacing, type and radius tokens, golden-ratio panels, click-only selection,
  fitted text, and repaints only while animating or busy.

### Fixed

- **The password file is read as documented.** Only its first line is used,
  and a symbolic link is refused rather than followed to a private file.
- **The newest backup is decided the same way everywhere.** Restoring and
  diffing without an ID used the file's modification time, which changes when
  backups are copied or synced, while listing and pruning used the timestamp
  name. `diff`, `status` and the newest backup all use the timestamp name now.
- **`diff` reads locked backups and shared save folders.** It unlocks an
  encrypted backup before listing its files, and compares only the files that
  belong to a game when several games share a folder.
- **`--since` sees edits inside a save folder**, and applies to one named game
  as well as `--all`. An absurdly large span is refused instead of overflowing.
- **`pandora config` honors `--config`** when showing the settings file and
  its status; `config set` refuses to overwrite a scalar setting with a table.
- **`pandora backups` shows backups of uninstalled games**, and `prune --dry-run`
  prints the IDs it would remove.
- **`restore --dry-run` checks the password and the checksum**, warns about a
  broken checksum, and no longer prints the entry count twice. A malformed
  checksum file is reported as broken rather than missing.
- **`export` leaves other files alone**, skipping only internal safety copies
  and refusing to overwrite an existing pack.
- **Custom backup output names keep their stem** when encrypted, and a failed
  encrypted backup leaves no partial file behind. `-y` avoids the game-choice
  prompt in `backup`, and `--all -o <file>` is refused instead of giving every
  game the same output path.

## 0.8.2

### Changed

- **`pandora-core` no longer depends on `clap`.** The arguments, the output
  format and the list of launcher names on the command line live in
  `pandora-cli`, where they belong. The engine keeps the launchers and the
  spans of time, and an interface is free of another interface's tools.
- **Passwords are read from a file, not the environment.**
  `PANDORA_PASSWORD_FILE` names a file whose first line is the password. The
  file must be private (mode `600`) and owned by the user, and is refused
  otherwise. `PANDORA_PASSWORD` is no longer read: environment variables are
  visible to other processes of the same user on Linux, are inherited by child
  processes and end up in crash dumps.
- **Locked backups use format version 4.** The end of a locked backup is now
  authenticated, so complete chunks can no longer be removed without
  detection. Version 3, 2 and 1 backups still open, and data after the end
  marker is refused.
- **Restore locks are operating system file locks.** A lock is released when
  its process exits, however it exits, so a crash can no longer block restores
  until the file is deleted by hand. The lock file is hidden and is no longer
  removed by another run.
- **Restores find backups filed under the name they were asked for**, so a
  restore by the wrong name no longer silently picks another backup when the
  game is not installed.
- **Permissions are kept in archives.** A restored save keeps the mode it was
  backed up with, instead of becoming readable by others.
- **Opening a folder is only offered on a desktop session.** The graphical
  interface hides the button on a headless or remote system.

### Fixed

- **`import` reads a pack as untrusted input.** It streams each file instead
  of expanding the whole pack first, and refuses a pack that is too large, has
  too many entries, contains a symbolic link, or names a file outside the
  backup folder.
- **An invalid anchored location in a manifest is refused** instead of falling
  back to the absolute path inside it.
- **`describe_restore` no longer reports a destination the restore would
  refuse.**
- **Symlink and duplicate entries in a backup archive are refused.**
- **Windows builds compile.** `LockFile` was called with the arguments of
  `LockFileEx`, so the Windows code could not be compiled at all, and the
  restore lock would have blocked instead of failing at once had the argument
  simply been dropped. `OpenProcess` was compared against `0` rather than
  against a null handle.

### New

- **Eden, for Switch and Switch 2 saves.** Saves are found per profile, under
  `nand/user/save/`, including a portable install's `user` folder. A game
  played by more than one profile gets one entry per profile, told apart by
  the profile in its name. The folders of the forks built from Eden's sources,
  Lichii and Fritchii, are looked for as well.
- **`pandora titles` names games that a launcher calls by ID.** `titles set`,
  `titles list` and `titles unset` write the same `titles.toml` that was
  already read, so there is no need to edit the file by hand. A name given to
  `switch` names a game in `yuzu`, `citron`, `torzu` and `eden` at once,
  because they read the same title IDs.
- **`pandora titles import` reads another program's title database**, such as
  the Switch database's `US.en.json`, so every game can be named without being
  named one at a time. The file is read entry by entry, so a large database is
  imported without being held in memory, and names that are already set are
  kept unless `--overwrite` is given.
- **`docs/format.md`** describes the archive and encryption formats, so a
  backup can be read without Pandora.
- **A format test** reads a backup written by hand from that document, and
  checks a locked backup made by Pandora round-trips.
- **The terminal interface can back up every game of a launcher** with `b`,
  and reports the reason for each failure.

## 0.8.1

### Fixed

- **Backups made in the same second are listed newest first.** When two
  backups were made in the same second, the second one got a number on its
  name (`_1`, `_2`, and so on). Those numbers were sorted as text, so `_10` and
  `_11` came out before `_2`. Because `prune` keeps the first ones in that
  list and deletes the rest, it could delete the newest backups and keep old
  ones. The numbers are now compared as numbers.

### Changed

- **The release script builds each part separately.** `scripts/package.sh`
  builds the command line, the terminal interface and the graphical interface
  one at a time. It also packs all three binaries into one `pandora-all`
  archive for each platform.
- **Windows builds work from Linux.** The script finds `cargo-xwin` in
  `~/.cargo/bin` even when that folder is not on `PATH`.
- **The release script covers Linux and Windows only.** macOS and FreeBSD are
  not built for now.
- **Checksums are written for every archive.** `dist/SHA256SUMS` lists each
  `.tar.gz` and `.zip` in `sha256sum` format, so `sha256sum -c SHA256SUMS`
  checks the whole release. Failure to write it stops the script.
- **The install script lives in `scripts/`.** Install commands now point at
  `scripts/install.sh`.
- **The graphical interface is no longer on the roadmap.** It is already
  started, and is described in the changelog above.
- **The command line docs no longer mention `--no-default-features`.**

## 0.8.0

The first release of the new Pandora.

### New

- **Pandora is on crates.io.** Install the parts you want:
  - `cargo install pandora-cli` gives you the command line.
  - `cargo install pandora-tui` gives you the terminal interface.
  - `cargo install pandora-cli --no-default-features` gives you the command
    line without the terminal libraries.

  The `pandora` name was taken on crates.io by an unrelated project, so the
  packages are called `pandora-cli`, `pandora-tui` and `pandora-core`. The
  commands they install are still `pandora` and `pandora-tui`.

- **The project is split into three crates.** `pandora-core` does all the work
  and has no interface in it, so any interface can be built on top of it.

- **One archive per part on the releases page.** Download just the command
  line, just the terminal interface, or both.

- **An install script.** It works out your system and puts the binaries in
  `~/.local/bin`:
  ```sh
  curl -fsSL https://codeberg.org/BarryLabs/pandora/raw/branch/main/scripts/install.sh | sh
  ```

- **Tests and builds now run on every push.**

- **There is a window now.** `pandora-gui` is the beginning of the graphical
  interface. It finds your games, shows what is backed up, and it sleeps when
  it has nothing to do, so it never takes resources from the machine it runs
  on. See [gui.md](gui.md).

- **`pandora gui` starts the window**, the same way `pandora tui` starts the
  terminal interface. Both start the separate program, so the three packages
  stay apart and the command line stays small.

- **Three shapes of the interface**: an overview, a library of cards, and a
  dense table.

- **Every backup says what is inside it.** A small `pandora.json` file is
  written inside the archive, saying which game it belongs to and where its
  saves were. A locked backup keeps its manifest locked too.

- **A backup can be restored when the game is not installed.** The manifest
  says where the saves were, so a backup can be put back on a new machine.

- **`pandora verify` checks the backups.** Every archive is checked against its
  checksum, without changing anything. The exit code is `3` when one is broken.

- **`pandora diff` says what changed** since the last backup.

- **`pandora export` and `pandora import`** pack every backup into one file, so
  it can be moved to another machine.

- **`pandora config set`, `get` and `unset`** change a setting without opening
  an editor.

- **The settings can say where a game's saves are.** The `saves` setting points
  Pandora at the folder that holds them, for the games it cannot work out on
  its own:

  ```toml
  [saves]
  "lutris:Escape from Tarkov" = "/home/me/Games/tarkov/drive_c/users/steamuser/AppData/LocalLow/Battlestate Games/Escape from Tarkov"
  ```

  It also adds a game Pandora knows nothing about, so a game that is not
  installed can still be restored.

- **`pandora backup --since` and `--only-outdated`** back up only the games
  that changed.

- **`pandora restore --to`** puts the saves somewhere else, which is useful
  when moving them.

- **The command line has global options**: `--config`, `--backup-dir`, `--yes`
  and `--no-color`.

- **The command line has exit codes**: `2` for something not found, `3` for a
  broken backup.

- **The terminal interface has an overview** of your games, backups and
  changes. It shows how much of your library is covered, lists the games that
  need a backup or that changed, and takes you straight to the one you pick.

- **The terminal interface searches as you type**, and shows the games that
  have backups but are not installed.

- **The terminal interface shows a spinner** while a backup or a restore is
  going on, instead of freezing.

- **A backup deleted in the terminal interface can be put back**, with `u`.

- **The terminal interface remembers where you were** and opens there next
  time.

- **The terminal interface can run without colour**, with `ui.no_color`.

### Changed

- **Encrypted backups are written without ever creating a plaintext copy.**
  The archive is locked as it is made. Before, a full unlocked zip was written
  to disk first, then locked and deleted, so the saves sat unlocked on the
  disk during the backup and after a crash.

- **New backups are compressed with zstd, not deflate.** On a real 1.7 GB tree,
  the default level gives the same size and speed as before. A lower level
  (`compression_level = 3`) is about 2.6 times faster for about 7 percent more
  size. Backups made by earlier versions still restore.

  **Backups made by 0.8.0 use zstd, which older versions of Pandora cannot
  read.** Older backups still open fine in 0.8.0.

- **Locked backups use a new format.** They are now written in small pieces,
  so locking a backup never needs a lot of memory, however big it is.

  **This means backups made by 0.8.0 cannot be opened by older versions of
  Pandora.** Backups made by older versions still open fine in 0.8.0.

- Exclude patterns now work as written. Before, a pattern like `*.tmp` or
  `cache*` never matched anything.

- Patterns are matched against the path inside the save folder, so a pattern
  no longer matches a parent folder by accident.

- A save file that is a symlink is now backed up, instead of being skipped.

- Steam games from every account on the system are now backed up. Before, only
  the first account was.

- A backup kept as both a locked and an unlocked copy now counts as one
  backup, and deleting it removes both.

- `pandora restore` only asks for a password when the backup really is locked,
  and says so plainly when `--decrypt` is used on a backup that is not locked.

- The terminal is no longer left broken if the terminal interface fails to
  start.

### Added

- **Bottles are backed up.** A bottle is a Wine prefix, and Pandora looks
  inside it for the saves, the same way it does for a Lutris game.
- **The settings window.** The button in the corner opens it. The theme, the
  folder the backups go in, whether they are locked with a password, whether a
  plain copy is kept, whether a backup is made before a restore, how many
  backups are kept, and what is backed up for Steam. Everything is written to
  the config file, so the command line and the terminal interface see it too.

### Fixed

- The names file was ignored when there was no settings file, so some games
  showed up as long IDs.
- A backup whose checksum could not be written now fails, instead of quietly
  having no checksum.
- Passwords are no longer trimmed, so a password can start or end with a space.
- Archives that try to write outside the target folder are refused.
- `pandora status` reads each folder once instead of twice.

- **The settings file can be written on Windows.** A file cannot be renamed
  over another one there, so saving the settings failed. The same goes for
  writing a locked backup and for putting a backup back.
- **Names that Windows will not have are made safe.** A game called `CON`, or
  one whose name ends in a dot, is now filed under a name every system will
  take.
- **Steam works on Windows and the BSDs again.** Part of the Steam code was
  only built on Linux and macOS, so it did not even compile on the others.
- **The backups go in the same place the settings say.** The settings point at
  the local data folder, but the fallback put them in the roaming one, which
  is a different place on Windows.
- **The window fills itself.** The box was only as tall as its contents, so
  there was a strip of nothing under it.
- **The window stays cheap.** The pulse was running for ever, so the app never
  slept, and the game list was laid out again every time it woke up. Both are
  fixed: the app now uses about a third of one percent of a core while it is
  waiting.
- **The shapes fit a small window.** The list of launchers and the game that is
  picked are left out when there is no room for them.
- **Lutris games are found in the right place.** The game definitions live in
  the data folder, not the settings one, so Pandora found nothing.

- **A Lutris game is no longer backed up as its whole prefix.** The prefix
  holds the game as well as the saves, and Tarkov is over 80 GB. Pandora looks
  inside the prefix for the save folders now, in the places Wine games use.

- **Lutris games that come from a store are left alone.** A Steam game played
  through Lutris keeps its saves with Steam, so it was being backed up twice.

- **Steam's own folders are not games any more.** `pandora list steam` used to
  show `App config`, `App ugc`, `App gamerecordings` and the rest of Steam's
  bookkeeping, plus the Proton runtimes and the shared prefix. Backing up
  every Steam game would have copied over a gigabyte of Proton files.

- **An archive keeps the time of each file.** Every entry used to say
  1980-01-01, so a restored save looked decades old. The times are kept now,
  in the archive and in the files that come out of it.

- **The manifest no longer repeats the whole file list.** It holds what
  Pandora needs to know — the game, where its saves were, and when the backup
  was made — and nothing else.

- **Two backups made in the same second no longer overwrite each other.** The
  second one gets a number added to its name, and both are kept.

- **A game is now always backed up and restored from the same folder.** Before,
  a backup made by ID and a restore made by name looked in different places, so
  a restore could say there were no backups when there were.

- **Launchers that work with IDs file their backups under the ID.** The folder
  no longer changes when a game is given a nicer name. Backups in the old
  folder are still found.

- **Byte counts are read properly now.** `1.5 MB` used to come out as `0.0 MB`.

- The settings `default_encrypt` and `keep_plaintext` are used now. Before,
  they were in the settings file but did nothing.

- The terminal interface asks for the password when the newest backup is
  locked. Before, nothing happened at all.

- A restore no longer fails when the save folder does not exist yet, which
  happened on a fresh install.

- A backup ID can no longer point outside the backup folder.

- A game called `.` or `..` no longer puts its backups in the wrong place.

- Backups of games that are no longer installed are pruned too.

- `pandora backup --all` looks for the games once instead of once per game.
