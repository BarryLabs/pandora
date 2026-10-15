{
  pkgs,
  config,
  ...
}: let
  winTarget = "x86_64-pc-windows-msvc";
  muslTarget = "x86_64-unknown-linux-musl";
in {
  env = {
    PROJECT = "Pandora";
    XWIN_ACCEPT_LICENSE = "YES";
    RUST_BACKTRACE = "1";
  };

  packages = with pkgs; [
    git
    jujutsu
    clang
    lld
    llvm
    zig
    zip
    cargo-zigbuild
    cargo-xwin
  ];

  difftastic.enable = true;

  scripts = {
    build-windows.exec = "cargo xwin build --target ${winTarget} --release \"$@\"";
    build-linux-musl-x86.exec = "cargo zigbuild --target ${muslTarget} --release \"$@\"";
    build-all.exec = ''
      build-windows && build-linux-musl-x86
    '';

    # Release build: Linux (static musl) and Windows (MSVC) everywhere, plus
    # macOS (Intel and Apple Silicon) when run on a Mac. Archives and SHA256SUMS
    # are written to dist/.
    release-build.exec = ''
      set -euo pipefail

      cd "''${DEVENV_ROOT:-$(git rev-parse --show-toplevel)}"

      require() {
          command -v "$1" >/dev/null 2>&1 || {
              echo "error: '$1' is required but not installed" >&2
              exit 1
          }
      }
      require cargo
      require zip
      require sha256sum
      require cargo-zigbuild
      require cargo-xwin

      VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
      DIST="dist"
      rm -rf "$DIST"
      mkdir -p "$DIST"

      # package <platform> <binary> <tar|zip> <binary file name>
      package() {
          local platform=$1 binary=$2 format=$3 exe=$4
          local name="pandora-v''${VERSION}-''${platform}"
          local stage="$DIST/$name"

          mkdir -p "$stage"
          cp "$binary" "$stage/$exe"
          cp README.md LICENSE "$stage/"
          cp -r docs "$stage/docs"

          if [ "$format" = "zip" ]; then
              (cd "$DIST" && zip -qr "$name.zip" "$name")
          else
              tar -C "$DIST" -czf "$DIST/$name.tar.gz" "$name"
          fi
          rm -rf "$stage"
          echo "packaged $name"
      }

      echo "==> Linux x86_64 (static musl, runs on any distro)"
      cargo zigbuild --target x86_64-unknown-linux-musl --release
      package linux-x86_64-musl target/x86_64-unknown-linux-musl/release/pandora tar pandora

      echo "==> Windows x86_64 (MSVC)"
      XWIN_ACCEPT_LICENSE=YES cargo xwin build --target x86_64-pc-windows-msvc --release
      package windows-x86_64 target/x86_64-pc-windows-msvc/release/pandora.exe zip pandora.exe

      if [ "$(uname -s)" = "Darwin" ]; then
          for arch in x86_64 aarch64; do
              echo "==> macOS $arch"
              cargo build --release --target "$arch-apple-darwin"
              package "macos-$arch" "target/$arch-apple-darwin/release/pandora" tar pandora
          done
      else
          echo "==> Skipping macOS: Apple targets need a macOS host."
      fi

      (cd "$DIST" && sha256sum pandora-v* > SHA256SUMS)
      echo "==> Done. Artifacts in $DIST/:"
      ls -1 "$DIST"
    '';
  };

  languages = {
    nix.enable = true;
    rust = {
      enable = true;
      channel = "stable";
      components = ["rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "rust-std"];
      targets =
        [winTarget muslTarget]
        ++ pkgs.lib.optionals pkgs.stdenv.isDarwin ["x86_64-apple-darwin" "aarch64-apple-darwin"];
    };
  };

  enterTest = ''
    cargo test
  '';

  enterShell = ''
    echo "Project: ${config.env.PROJECT}"
    echo "--------------------------------"
    git --version
    jj --version
    cargo --version
    rustc --version
  '';

  # git-hooks.hooks = {
  #   rustfmt.enable = true;
  #   clippy = {
  #     enable = true;
  #     settings.denyWarnings = true;
  #   };
  # };
}
