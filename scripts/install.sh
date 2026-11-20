#!/bin/sh
# Install Pandora from the releases page.
#
#   curl -fsSL https://codeberg.org/BarryLabs/pandora/raw/branch/main/install.sh | sh
#
# What to install:
#
#   ./install.sh cli     the command line only
#   ./install.sh tui     the terminal interface only
#   ./install.sh gui     the graphical interface only
#   ./install.sh all     all three (the default)
#
# The binaries go into ~/.local/bin, or into PREFIX/bin when PREFIX is set.

set -eu

REPO="BarryLabs/pandora"
# Override this to install from a mirror.
BASE="${PANDORA_BASE_URL:-https://codeberg.org/$REPO}"

COMPONENT="all"
PREFIX="${PREFIX:-$HOME/.local}"
VERSION="${VERSION:-}"

usage() {
    cat <<'EOF'
Usage: install.sh [cli|tui|gui|all]

  cli    install the command line interface (pandora)
  tui    install the terminal interface (pandora-tui)
  gui    install the graphical interface (pandora-gui)
  all    install all three (default)

Environment:
  PREFIX    where to install, default $HOME/.local
  VERSION   a specific release, default the newest one
EOF
}

case "${1:-all}" in
    cli|tui|gui|all) COMPONENT="$1" ;;
    -h|--help)   usage; exit 0 ;;
    *)           echo "error: unknown option '$1'" >&2; usage >&2; exit 1 ;;
esac

if [ $# -gt 0 ]; then shift; fi

case "$(uname -s)" in
    Linux)  os="linux" ;;
    Darwin) os="macos" ;;
    *)      echo "error: unsupported system '$(uname -s)'" >&2; exit 1 ;;
esac

case "$(uname -m)" in
    x86_64|amd64)  arch="x86_64" ;;
    aarch64|arm64) arch="aarch64" ;;
    *)             echo "error: unsupported architecture '$(uname -m)'" >&2; exit 1 ;;
esac

# macOS builds use the plain platform name.
if [ "$os" = "macos" ]; then
    platform="macos-$arch"
else
    platform="$os-$arch"
fi

# The newest published release, not the version on the main branch: main is
# often ahead of the last release, and that version has no archives yet. So
# there is no fallback to Cargo.toml. If the server cannot say which release is
# newest, say so and ask for VERSION, rather than guess.
if [ -z "$VERSION" ]; then
    VERSION=$(curl -fsSL "$BASE/api/v1/repos/$REPO/releases/latest" 2>/dev/null \
        | sed -n 's/.*"tag_name":"v\([^"]*\)".*/\1/p' | head -n 1)
fi

if [ -z "$VERSION" ]; then
    echo "error: could not find the newest release at $BASE" >&2
    echo "       set VERSION to the release you want, for example VERSION=0.8.0" >&2
    exit 1
fi

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

install_one() {
    component="$1"
    binary="$2"

    archive="$component-v$VERSION-$platform.tar.gz"
    url="$BASE/releases/download/v$VERSION/$archive"

    echo "==> downloading $archive"
    if ! curl -fsSL "$url" -o "$TMP/$archive"; then
        echo "error: could not download $url" >&2
        exit 1
    fi

    echo "==> unpacking"
    tar -C "$TMP" -xzf "$TMP/$archive"

    mkdir -p "$PREFIX/bin"
    install -m 755 "$TMP/$component-v$VERSION-$platform/$binary" "$PREFIX/bin/$binary"
    echo "==> installed $PREFIX/bin/$binary"
}

case "$COMPONENT" in
    cli) install_one pandora pandora ;;
    tui) install_one pandora-tui pandora-tui ;;
    gui) install_one pandora-gui pandora-gui ;;
    all)
        install_one pandora pandora
        install_one pandora-tui pandora-tui
        install_one pandora-gui pandora-gui
        ;;
esac

case ":$PATH:" in
    *":$PREFIX/bin:"*) ;;
    *)
        echo
        echo "note: $PREFIX/bin is not on your PATH."
        echo "      add this to your shell profile:"
        echo "        export PATH=\"\$PATH:$PREFIX/bin\""
        ;;
esac

echo
echo "Pandora $VERSION is ready. Try: $PREFIX/bin/pandora --help"
