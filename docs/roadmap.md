# Roadmap

What is coming, roughly. This is a plan, not a promise.

## A graphical interface

The window has started. It finds your games, shows what is backed up, and it
sleeps when it has nothing to do, so it never takes resources from the machine
it runs on.

The work is in [`pandora-gui`](../crates/pandora-gui), and it is built on
`egui`. The plan for what it should look like is in [gui.md](gui.md).

## More than saves

Right now Pandora backs up saves. The plan is to cover everything else a game
puts on your disk: screenshots, mods, cheats and settings. The groundwork is
there, since several launchers already point Pandora at those folders.

## Cloud storage

Keep backups somewhere other than your own disk, so they survive a dead drive
and can be shared.

- [ ] S3-compatible storage (AWS, Cloudflare R2, Backblaze B2, MinIO)
- [ ] Google Cloud Storage
- [ ] Azure Blob Storage
- [ ] Consumer drives (Google Drive, OneDrive, Dropbox)
- [ ] Locking files before they are uploaded, so the provider never sees them
- [ ] Keeping the prune rules working for remote backups

## Moving saves between machines

- [ ] Push and pull a backup across the local network
- [ ] A small self-hosted server for syncing
- [ ] Syncing between two Pandora installs
- [ ] Deciding what to do when the same save changed on both machines
- [ ] Picking up where a transfer stopped
