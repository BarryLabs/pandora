# Roadmap

What is coming, roughly. This is a plan, not a promise.

## More than saves

Right now Pandora backs up saves. The plan is to cover everything else a game
puts on your disk: screenshots, mods, cheats and settings. The groundwork is
there, since several launchers already point Pandora at those folders.

## For a hosted service

The local tool is ready to back up and restore on one machine. Offering it as
a service needs work that is not in the code yet, and is tracked here so it is
not mistaken for done:

- [x] A storage backend that keeps encrypted backups as opaque objects, with
      the format in [format.md](format.md) as the contract. `pandora_core::storage`
      defines the `Backend` trait and a local `LocalBackend`; cloud providers
      can implement the same trait.
- [ ] An authentication and authorization model for devices and accounts
- [ ] Quotas, upload limits and per-tenant isolation
- [ ] A documented retention and deletion guarantee
- [x] A "new machine" recovery test as the acceptance test for the service,
      in `crates/pandora-core/tests/storage.rs`: an encrypted backup and its
      checksum stored as opaque objects on one machine are recovered on a
      second machine with a different config and no shared paths.

Until then, `pandora export` and `pandora import` move backups between your own
machines. They are local tools: do not point them at a file you did not make
or trust.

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
