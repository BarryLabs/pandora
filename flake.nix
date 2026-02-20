{
  description = "Pandora";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        config = {
          packageVersion = "0.1.2";
          packageName = "pandora";
        };
        rustVersion = pkgs.rust-bin.stable.latest.default;
        rustPlatform = pkgs.makeRustPlatform {
          cargo = rustVersion;
          rustc = rustVersion;
        };
        rustBuild = rustPlatform.buildRustPackage {
          pname = config.packageName;
          version = config.packageVersion;
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          buildInputs = with pkgs; [ pkg-config ];
        };
        dockerImage = pkgs.dockerTools.buildLayeredImage {
          name = config.packageName;
          tag = config.packageVersion;
          contents = [ rustBuild ];
          config = {
            Cmd = [ "${rustBuild}/bin/${config.packageName}" ];
          };
        };
      in
      {
        packages = {
          default = rustBuild;
          docker = dockerImage;
        };
        devShells.default =
          with pkgs;
          mkShell {
            nativeBuildInputs = [
              pkgsCross.mingwW64.buildPackages.gcc
            ];
            buildInputs = [
              openssl
              pkg-config
              (rust-bin.stable.latest.default.override {
                extensions = [
                  "rust-src"
                  "rust-analyzer"
                ];
                targets = [
                  "x86_64-pc-windows-gnu"
                  "x86_64-unknown-linux-gnu"
                  "aarch64-unknown-linux-gnu"
                ];
              })
            ];

            shellHook = ''
              export RUSTUP_HOME="$(pwd)/.rustup"
              export CARGO_HOME="$(pwd)/.cargo"
              export PATH="$CARGO_HOME/bin:$PATH"
              mkdir -p "$RUSTUP_HOME/toolchains"
              rustup override set local 2>/dev/null || true
              echo "Rustup override active for: $(pwd)"
            '';
          };
      }
    );
}
