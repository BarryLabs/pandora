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
    # macOS (Intel and Apple Silicon) when run on a Mac.
    #
    # Every component is packaged on its own, so a user can download only the
    # command line interface, only the terminal interface, or both:
    #
    #   pandora-v<version>-<platform>.<ext>      the command line interface
    #   pandora-tui-v<version>-<platform>.<ext>  the terminal interface
    #
    # Archives and SHA256SUMS are written to dist/.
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

      # The version lives in [workspace.package]; ask cargo for it so there is
      # one place to change it.
      VERSION=$(cargo pkgid -p pandora-core | sed 's/.*[#@]//')
      DIST="dist"
      rm -rf "$DIST"
      mkdir -p "$DIST"

      # package <component> <platform> <binary> <tar|zip> <binary file name>
      #
      # The component is the name of the archive, the binary is the file that
      # was built.
      package() {
          local component=$1 platform=$2 binary=$3 format=$4 exe=$5
          local name="$component-v''${VERSION}-''${platform}"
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

      # Build both binaries for one target and package them.
      package_all() {
          local platform=$1 target=$2 format=$3 exe_suffix=$4

          cargo build --release --target "$target" -p pandora-cli -p pandora-tui

          package pandora "$platform" \
              "target/$target/release/pandora$exe_suffix" "$format" "pandora$exe_suffix"
          package pandora-tui "$platform" \
              "target/$target/release/pandora-tui$exe_suffix" "$format" "pandora-tui$exe_suffix"
      }

      echo "==> Linux x86_64 (static musl, runs on any distro)"
      cargo zigbuild --target x86_64-unknown-linux-musl --release -p pandora-cli -p pandora-tui
      package pandora linux-x86_64-musl \
          target/x86_64-unknown-linux-musl/release/pandora tar pandora
      package pandora-tui linux-x86_64-musl \
          target/x86_64-unknown-linux-musl/release/pandora-tui tar pandora-tui

      echo "==> Windows x86_64 (MSVC)"
      XWIN_ACCEPT_LICENSE=YES cargo xwin build --target x86_64-pc-windows-msvc --release \
          -p pandora-cli -p pandora-tui
      package pandora windows-x86_64 \
          target/x86_64-pc-windows-msvc/release/pandora.exe zip pandora.exe
      package pandora-tui windows-x86_64 \
          target/x86_64-pc-windows-msvc/release/pandora-tui.exe zip pandora-tui.exe

      if [ "$(uname -s)" = "Darwin" ]; then
          for arch in x86_64 aarch64; do
              echo "==> macOS $arch"
              package_all "macos-$arch" "$arch-apple-darwin" tar ""
          done
      else
          echo "==> Skipping macOS: Apple targets need a macOS host."
      fi

      (cd "$DIST" && sha256sum pandora-v* pandora-tui-v* > SHA256SUMS)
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
