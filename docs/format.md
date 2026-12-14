# The backup format

Pandora backs a game up as a ZIP archive, and locks it with a password when
asked. This page describes both so another program can read a backup without
Pandora, and so a change to the format can be checked against it.

Everything is written in little-endian byte order unless it says otherwise.

## The archive

A backup is an ordinary ZIP file with these properties:

- **Compression.** Each entry is stored uncompressed (level `0`) or compressed
  with zstd (levels `1` to `9`). The method is recorded per entry, so either
  reads back.
- **Times.** Every entry keeps the modification time of the file it holds.
- **Names.** Entry names use `/` between parts on every system, and are
  relative to the save folder. A single-file save is one entry named after the
  file.
- **The manifest.** One entry, `pandora.json`, describes the backup. It is
  written last and never restored into the save folder.

### `pandora.json`

```json
{
  "version": 1,
  "launcher": "xemu",
  "game": "Xemu",
  "game_id": null,
  "save_path": "/home/me/.local/share/xemu/xbox_hdd.qcow2",
  "location": { "anchor": "home", "relative": "Games/xemu/xbox_hdd.qcow2" },
  "created": "2026-12-01T12:00:00+00:00",
  "game_files": null,
  "pandora_version": "0.8.2"
}
```

| Field | Meaning |
|-------|---------|
| `version` | The manifest format. A build refuses a version it does not know. |
| `launcher` | The launcher the game belongs to, in lower case. |
| `game` | The game's name. |
| `game_id` | The ID, for launchers that name games by ID. |
| `save_path` | Where the saves were on the machine that made the backup. |
| `location` | The same place as an anchor and a path beneath it. |
| `created` | When the backup was made, as RFC 3339. |
| `game_files` | The files that belong to this game, when it shares a folder. |
| `pandora_version` | The version of Pandora that wrote the archive. |

`location` is what a restore on another machine uses, because `save_path`
contains a username and a layout that machine may not have. The anchors are:

| Anchor | The folder it means |
|--------|---------------------|
| `home` | The user's home folder |
| `config` | The per-user configuration folder |
| `data` | The per-user data folder |

`relative` uses `/` between parts and is refused when it is empty, starts with
`/`, contains `\` or `:`, or contains a `..` part. A manifest without
`location` is restored from `save_path` instead, but only when that path is
inside the user's home folder unless the user picked a folder explicitly.

The manifest is read with a limit of 1 MiB.

## A locked backup

A locked backup is one file, written with the `.zip.enc` extension. The name is
the same as the plaintext archive's would be.

```text
offset  size  field
0       4     magic, the ASCII bytes "PNDR"
4       1     format version, currently 4
5       12    Argon2id settings: memory KiB, iterations, lanes (u32 each)
17      16    salt
33      12    base nonce
45      ...   chunks
```

Each chunk is:

```text
size  field
4     length of the plaintext, in bytes (u32)
n     ChaCha20-Poly1305 ciphertext, which is the plaintext plus a 16-byte tag
```

The end of the stream is a chunk with a length of zero and no plaintext. It is
still authenticated: it is encrypted and tagged like any other chunk, so the
number of chunks cannot be changed without the tag failing.

### Keys and nonces

- The key is 32 bytes from Argon2id (version `0x13`) over the password and the
  salt, with the settings from the header.
- The nonce of chunk `i` is the base nonce with `i` written as a little-endian
  `u64` in its last 8 bytes.
- Each chunk's associated data is the file prefix (header, salt and base
  nonce), the chunk's index as a `u64`, and the plaintext length as a `u32`.
  Changing the header, the order of the chunks, or a length therefore makes
  decryption fail.

The settings in the header are checked against limits before any work is done,
so a crafted file cannot ask for an unreasonable amount of memory or time.

### Reading older backups

| Version | What it is |
|---------|------------|
| 4 | The format above. |
| 3 | The same, except the zero-length end marker has no tag. Version 3 files are still read, and are refused if data follows the end marker. |
| 2 | One ChaCha20-Poly1305 message over the whole file, with the header as associated data. |
| 1 | No header: salt, nonce, and one message. The key settings come from the settings in force at the time. |

A plaintext ZIP followed by `.sha256` sidecar is the unlocked format. The
sidecar holds the hex SHA-256 of the archive and its file name, in the usual
`sha256sum` layout.

## A pack

A pack written by `pandora export` is one locked file, in the same format as
a locked backup. Its plaintext is an uncompressed-by-Pandora ZIP holding the
backup folder, with the names of the games as entry names. Since the outside
is a locked file, those names are not readable until the pack is opened with
its password.

A pack written before 0.8.3 is a plain ZIP of the backup folder, and is still
read as one.

## What the format does not promise

- It does not hide the size of a backup, or how many files it holds.
- It does not stop a backup from being deleted or replaced by someone who can
  write to the folder it is in. The checksum sidecar catches accidental
  damage, not a deliberate replacement.
- It does not authenticate the file name or the `.sha256` sidecar. A locked
  backup still needs its sidecar to be checked; it is checked when present.