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
  };

  languages = {
    nix.enable = true;
    rust = {
      enable = true;
      channel = "stable";
      components = ["rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "rust-std"];
      targets = [winTarget muslTarget];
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
