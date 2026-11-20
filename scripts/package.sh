#!/bin/sh
# Build Pandora's binaries and package them the way install.sh expects.
#
#   scripts/package.sh                 build for this machine
#   scripts/package.sh linux-musl      build a named target (see TARGETS below)
#   scripts/package.sh all             build every target that is set up here
#
# Output goes to dist/:
#   dist/pandora-v<VER>-<plat>.tar.gz
#   dist/pandora-tui-v<VER>-<plat>.tar.gz
#   dist/pandora-gui-v<VER>-<plat>.tar.gz
#   dist/SHA256SUMS
#
# Each archive unpacks to a folder named after itself, containing the binary.
# Cross targets need their toolchain installed:
#   rustup target add x86_64-unknown-linux-musl

set -eu

cd "$(dirname "$0")/.."

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
if [ -z "$VERSION" ]; then
    echo "error: could not read the version from Cargo.toml" >&2
    exit 1
fi

# name -> rust target triple. The name is what appears in the archive.
# musl gives a Linux binary that runs on any distro (the CLI and TUI only).
target_for() {
    case "$1" in
        linux-x86_64)        echo "x86_64-unknown-linux-gnu" ;;
        linux-x86_64-musl)   echo "x86_64-unknown-linux-musl" ;;
        linux-aarch64)       echo "aarch64-unknown-linux-gnu" ;;
        linux-aarch64-musl)  echo "aarch64-unknown-linux-musl" ;;
        macos-x86_64)        echo "x86_64-apple-darwin" ;;
        macos-aarch64)       echo "aarch64-apple-darwin" ;;
        windows-x86_64)      echo "x86_64-pc-windows-msvc" ;;
        *) return 1 ;;
    esac
}

ALL_PLATFORMS="linux-x86_64 linux-x86_64-musl linux-aarch64 linux-aarch64-musl macos-x86_64 macos-aarch64 windows-x86_64"

# Ask the host for its own platform name, matching the names above.
host_platform() {
    os=$(uname -s)
    arch=$(uname -m)
    case "$arch" in
        amd64) arch=x86_64 ;;
        arm64) arch=aarch64 ;;
    esac
    case "$os" in
        Linux)  echo "linux-$arch" ;;
        Darwin) echo "macos-$arch" ;;
        MINGW*|MSYS*|CYGWIN*) echo "windows-$arch" ;;
        *) echo "error: unknown host '$os'" >&2; return 1 ;;
    esac
}

# Each component and the binary it produces. The package name in the archive
# is the component; the binary keeps its own name.
COMPONENTS="pandora:pandora pandora-tui:pandora-tui pandora-gui:pandora-gui"

# The GUI needs a windowing stack that the musl targets do not provide, so it
# is only built for the glibc and native targets.
component_allowed() {
    case "$1:$2" in
        pandora-gui:*-musl) return 1 ;;
    esac
    return 0
}

exe_suffix() {
    case "$1" in
        windows-*) echo ".exe" ;;
        *) echo "" ;;
    esac
}

build_platform() {
    plat="$1"
    target=$(target_for "$plat") || { echo "error: unknown platform '$plat'" >&2; exit 1; }
    suffix=$(exe_suffix "$plat")

    echo "==> building $plat ($target)"
    cargo build --release --locked --target "$target" \
        -p pandora-cli -p pandora-tui -p pandora-gui

    for entry in $COMPONENTS; do
        component="${entry%%:*}"
        binary="${entry##*:}"
        component_allowed "$component" "$plat" || continue

        name="$component-v$VERSION-$plat"
        stage="dist/.stage/$name"
        rm -rf "$stage"
        mkdir -p "$stage"

        src="target/$target/release/$binary$suffix"
        if [ ! -f "$src" ]; then
            echo "error: missing $src" >&2
            exit 1
        fi
        cp "$src" "$stage/$binary$suffix"
        cp LICENSE README.md "$stage/" 2>/dev/null || true

        # Windows users expect a zip; everything else gets a tarball.
        case "$plat" in
            windows-*)
                archive="dist/$name.zip"
                rm -f "$archive"
                (cd dist/.stage && zip -qr "../$name.zip" "$name")
                ;;
            *)
                archive="dist/$name.tar.gz"
                tar -C dist/.stage -czf "$archive" "$name"
                ;;
        esac
        echo "    $archive"
    done
    rm -rf dist/.stage
}

mkdir -p dist

case "${1:-host}" in
    host)
        build_platform "$(host_platform)"
        ;;
    all)
        for plat in $ALL_PLATFORMS; do
            if ! rustup target list --installed 2>/dev/null | grep -q "^$(target_for "$plat")\$"; then
                echo "==> skipping $plat (target not installed: rustup target add $(target_for "$plat"))"
                continue
            fi
            build_platform "$plat"
        done
        ;;
    -h|--help)
        sed -n '2,15p' "$0"
        exit 0
        ;;
    *)
        build_platform "$1"
        ;;
esac

if command -v sha256sum >/dev/null; then
    hash_cmd="sha256sum"
else
    hash_cmd="shasum -a 256"
fi
(cd dist && rm -f SHA256SUMS && $hash_cmd ./*.tar.gz ./*.zip > SHA256SUMS 2>/dev/null) || true

echo
echo "Done. Archives in dist/:"
ls -1 dist | grep -v SHA256SUMS
echo
echo "Checksums: dist/SHA256SUMS"
