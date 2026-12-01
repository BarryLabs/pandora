# VHS script for the README CLI demo GIF.
# Regenerate with: vhs scripts/cli-demo.tape
# Runs against the sandbox in ~/pandora-test so no real saves are shown.

Output assets/cli-demo.gif

Set Shell "bash"
Set FontSize 16
Set Width 1100
Set Height 620
Set Padding 20
Set Theme "Dracula"
Set TypingSpeed 60ms

Hide
Type "cd ~/pandora-test && export PANDORA_CONFIG_PATH=$HOME/pandora-test/config.toml && alias pandora=$HOME/Projects/pandora/target/release/pandora && pandora --backup-dir $HOME/pandora-test/backups reset && clear"
Enter
Sleep 500ms
Show

Type "pandora list --all"
Sleep 500ms
Enter
Sleep 2500ms

Type "pandora list steam"
Sleep 500ms
Enter
Sleep 2s

Type "pandora backup steam Hades -y"
Sleep 500ms
Enter
Sleep 2s

Type "pandora backup mupen64plus"
Sleep 300ms
Type " 'Ocarina of Time' -y"
Sleep 500ms
Enter
Sleep 2s

Type "pandora backup xemu Halo -y"
Sleep 500ms
Enter
Sleep 2s

Type "pandora backups steam Hades"
Sleep 500ms
Enter
Sleep 2s

Type "pandora restore steam Hades --dry-run"
Sleep 500ms
Enter
Sleep 2500ms
