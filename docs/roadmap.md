# Roadmap

This is a rough plan, not a commitment. Items are listed roughly in priority order within each section.

## Supported launchers (v0.7.0)

Nintendo: Azahar, Cemu, Citra, Citron, Dolphin, MelonDS, Mesen, mGBA, Mupen64Plus, Nestopia, SameBoy, Torzu, Yuzu

Sony PlayStation: DuckStation, PCSX2, PPSSPP, RPCS3, ShadPS4, Vita3K

Sega: Flycast

Microsoft Xbox: Xemu, Xenia

Arcade: MAME

Multi-system: RetroArch, Mednafen, ares

Adventure and other: ScummVM

Store and launchers: Lutris, Steam

## Planned launchers

### Nintendo

- [ ] Ryujinx
- [ ] DeSmuME
- [ ] Snes9x
- [ ] bsnes / higan
- [ ] FCEUX

### Sega

- [ ] Redream
- [ ] Kega Fusion
- [ ] BlastEm

### Arcade and multi-system

- [ ] FinalBurn Neo
- [ ] OpenEmu

### PC, DOS, and other engines

- [ ] DOSBox
- [ ] DOSBox-X
- [ ] DOSBox-Staging
- [ ] PCem
- [ ] 86Box
- [ ] Wine / CrossOver

### Store and launcher platforms

- [ ] Epic Games Launcher
- [ ] GOG Galaxy
- [ ] itch.io
- [ ] LaunchBox
- [ ] Heroic Games Launcher
- [ ] Bottles

### Frontends and appliance OSes

- [ ] EmuDeck
- [ ] Batocera
- [ ] Recalbox
- [ ] ChimeraOS

## Cloud storage

Back up to remote storage, not just local folders, so saves survive a dead drive and can be shared between machines.

- [ ] Generic S3-compatible backend (AWS S3, Cloudflare R2, Backblaze B2, MinIO, and similar)
- [ ] Google Cloud Storage backend
- [ ] Azure Blob Storage backend
- [ ] Consumer drives (Google Drive, OneDrive, Dropbox), probably through an existing sync tool such as rclone
- [ ] Client-side encryption before upload, so the provider never sees plaintext saves
- [ ] Per-backend credentials stored in config, or read from environment variables
- [ ] Retention and prune rules that apply to remote backups

## Networking

Move saves between machines directly, without relying on a cloud provider.

- [ ] Push and pull a backup to another machine on the local network
- [ ] Optional self-hosted sync server with a small HTTP API
- [ ] Peer-to-peer sync between two Pandora installs, with authentication
- [ ] Conflict handling when the same save changed on two machines
- [ ] Transfer resume for large save files
