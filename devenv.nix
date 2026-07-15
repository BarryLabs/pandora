{ pkgs, config, ... }:

{
  env ={
    PROJECT = "Pandora";
  };
  
  packages = [
    pkgs.git
    pkgs.jujutsu
  ];

  difftastic.enable = true;

  languages = {
    nix.enable = true;
    rust.enable = true;
  };

  enterShell = ''
    echo "Version Check:"
    echo "--------------"
    echo " "
    echo ${toString config.env.PROJECT}
    git --version
    jj version
    cargo --version
  '';
}
