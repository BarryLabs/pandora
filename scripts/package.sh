#!/bin/sh
# Build Pandora's binaries and package them the way install.sh expects.
#
#   scripts/package.sh                     build for this machine
#   scripts/package.sh linux-x86_64        build a named target (see target_for)
#   scripts/package.sh all                 build every default target that is set up here
#
# Each target builds the three parts separately (cli, tui, gui), then packs
# them into one archive together:
#
#   dist/pandora-v<VER>-<plat>.tar.gz          the CLI
#   dist/pandora-tui-v<VER>-<plat>.tar.gz      the TUI
#   dist/pandora-gui-v<VER>-<plat>.tar.gz      the GUI
#   dist/pandora-all-v<VER>-<plat>.tar.gz      all three binaries in one archive
#   dist/SHA256SUMS
#
# Windows targets use .zip instead of .tar.gz. Each archive unpacks to a folder
# named after itself, containing the binaries.
# Cross targets need their toolchain installed:
#   rustup target add x86_64-unknown-linux-musl

set -eu

cd "$(dirname "$0")/.."

# cargo installs its tools (cargo-xwin, etc.) into ~/.cargo/bin, which is not
# always on PATH for non-interactive shells. Add it so the checks below see them.
PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
export PATH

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
        windows-x86_64)      echo "x86_64-pc-windows-msvc" ;;
        *) return 1 ;;
    esac
}

ALL_PLATFORMS="linux-x86_64 linux-aarch64 windows-x86_64"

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
        MINGW*|MSYS*|CYGWIN*) echo "windows-$arch" ;;
        *) echo "error: unknown host '$os'" >&2; return 1 ;;
    esac
}

# Each component, the cargo package that builds it, and the binary it produces.
# The archive name uses the component; the binary keeps its own name.
COMPONENTS="pandora:pandora-cli:pandora pandora-tui:pandora-tui:pandora-tui pandora-gui:pandora-gui:pandora-gui"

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

# Pack one archive from the staged folder dist/.stage/<name>.
# Windows users expect a zip; everything else gets a tarball.
pack() {
    plat="$1"
    name="$2"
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
}

build_platform() {
    plat="$1"
    target=$(target_for "$plat") || { echo "error: unknown platform '$plat'" >&2; exit 1; }
    suffix=$(exe_suffix "$plat")

    echo "==> building $plat ($target)"

    # Build the cargo packages one at a time so each part is built on its own.
    # The release profile is shared, so anything already built is reused.
    if [ "$plat" = "windows-x86_64" ]; then
        # Linking an MSVC binary needs the Windows SDK. cargo-xwin fetches
        # it and drives clang-cl and lld-link, so this works from Linux.
        if ! command -v cargo-xwin >/dev/null 2>&1; then
            echo "error: cargo-xwin is needed for $plat: cargo install cargo-xwin" >&2
            return 1
        fi
        cargo_build="cargo xwin build"
    else
        cargo_build="cargo build"
    fi

    built_bins=""
    for entry in $COMPONENTS; do
        component="${entry%%:*}"
        rest="${entry#*:}"
        package="${rest%%:*}"
        binary="${rest##*:}"
        component_allowed "$component" "$plat" || continue

        echo "    -> $component"
        $cargo_build --release --locked --target "$target" -p "$package"

        src="target/$target/release/$binary$suffix"
        if [ ! -f "$src" ]; then
            echo "error: missing $src" >&2
            exit 1
        fi

        # One archive per component.
        name="$component-v$VERSION-$plat"
        stage="dist/.stage/$name"
        rm -rf "$stage"
        mkdir -p "$stage"
        cp "$src" "$stage/$binary$suffix"
        cp LICENSE README.md "$stage/" 2>/dev/null || true
        pack "$plat" "$name"
        rm -rf dist/.stage

        built_bins="$built_bins $src:$binary$suffix"
    done

    # One archive with every binary that was built for this platform.
    name="pandora-all-v$VERSION-$plat"
    stage="dist/.stage/$name"
    rm -rf "$stage"
    mkdir -p "$stage"
    for pair in $built_bins; do
        src="${pair%%:*}"
        dest="${pair##*:}"
        cp "$src" "$stage/$dest"
    done
    cp LICENSE README.md "$stage/" 2>/dev/null || true
    pack "$plat" "$name"
    rm -rf dist/.stage
}

mkdir -p dist

case "${1:-host}" in
    host)
        build_platform "$(host_platform)"
        ;;
    all)
        # Keep going after a failure, so one missing toolchain does not stop
        # the others, then report what worked at the end.
        built=""
        failed=""
        for plat in $ALL_PLATFORMS; do
            if ! rustup target list --installed 2>/dev/null | grep -q "^$(target_for "$plat")\$"; then
                echo "==> skipping $plat (target not installed: rustup target add $(target_for "$plat"))"
                failed="$failed $plat(not installed)"
                continue
            fi
            if (build_platform "$plat"); then
                built="$built $plat"
            else
                echo "==> FAILED $plat"
                failed="$failed $plat"
            fi
        done
        echo
        echo "Built:${built:- none}"
        echo "Not built:${failed:- none}"
        [ -z "$failed" ] || { echo "Some targets did not build. See the errors above."; exit 1; }
        ;;
    -h|--help)
        sed -n '2,20p' "$0"
        exit 0
        ;;
    *)
        build_platform "$1"
        ;;
esac

# Checksums for every archive in dist/, in the usual `sha256sum` format so
# people can check them with `sha256sum -c SHA256SUMS`.
if command -v sha256sum >/dev/null 2>&1; then
    hash_cmd="sha256sum"
else
    hash_cmd="shasum -a 256"
fi
(
    cd dist
    rm -f SHA256SUMS
    ls -1 ./*.tar.gz ./*.zip | sort | xargs $hash_cmd > SHA256SUMS
) || { echo "error: could not write dist/SHA256SUMS" >&2; exit 1; }

echo
echo "Done. Archives in dist/:"
ls -1 dist | grep -v SHA256SUMS
echo
echo "Checksums: dist/SHA256SUMS"
