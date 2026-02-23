{
  description = "Minimal Rust Flake";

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
          packageVersion = "0.2.0";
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
          created = "now";
          maxLayers = 100;
          contents = with pkgs; [
            musl
            cacert
            tzdata
          ];
          config = {
            Entrypoint = [ "/bin/${config.packageName}" ];
            Cmd = [ "list" ];
            Env = [
              "SSL_CERT_FILE=/etc/ssl/certs/ca-bundle.crt"
              "TZDIR=/share/zoneinfo"
            ];
            User = "1000:1000";
          };
          # fakeRootCommands = ''
          #   mkdir -p ./tmp ./home
          #   chmod 777 ./tmp
          # '';
        };
        windows =
          let
            pkgsCross = import nixpkgs {
              inherit system;
              inherit overlays;
              crossSystem = {
                config = "x86_64-w64-mingw32";
                libc = "msvcrt";
              };
            };
          in
          pkgsCross.pkgsCross.mingwW64.rustPlatform.buildRustPackage {
            pname = config.packageName;
            version = config.packageVersion;
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            nativeBuildInputs = with pkgsCross; [
              pkg-config
            ];
            CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${pkgsCross.pkgsCross.mingwW64.stdenv.cc}/bin/x86_64-w64-mingw32-gcc";
            CARGO_BUILD_TARGET = "x86_64-pc-windows-gnu";
            doCheck = false;
          };
        musl =
          let
            pkgsMusl = import nixpkgs {
              inherit system;
              crossSystem = {
                config = "x86_64-unknown-linux-musl";
              };
              inherit overlays;
            };
          in
          pkgsMusl.rustPlatform.buildRustPackage {
            pname = config.packageName + "musl";
            version = config.packageVersion;
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            nativeBuildInputs = with pkgsMusl; [
              pkg-config
            ];
            buildInputs = with pkgsMusl.pkgsStatic; [
              openssl
            ];
            CARGO_BUILD_TARGET = "x86_64-unknown-linux-musl";
            CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = "x86_64-linux-musl-gcc";
            RUSTFLAGS = "-C target-feature=+crt-static";
          };
      in
      {
        packages = {
          default = rustBuild;
          windows = windows;
          musl = musl;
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
              })
            ];

            shellHook = ''
              export RUSTUP_HOME="$(pwd)/.rustup"
              export CARGO_HOME="$(pwd)/.cargo"
              export PATH="$CARGO_HOME/bin:$PATH"
              mkdir -p "$RUSTUP_HOME/toolchains"
               mkdir -p .cargo
              cat > .cargo/config.toml << 'EOF'
              [target.x86_64-pc-windows-gnu]
              linker = "x86_64-w64-mingw32-gcc"

              [target.x86_64-unknown-linux-musl]
              linker = "x86_64-linux-musl-gcc"
              rustflags = ["-C", "target-feature=+crt-static"]
              EOF
              rustup override set local 2>/dev/null || true
              echo "Rustup override active for: $(pwd)"
            '';
          };
      }
    );
}
