# VHS script for the README TUI demo GIF.
# Regenerate with: vhs scripts/tui-demo.tape
# Runs pandora-tui against the sandbox in ~/pandora-test so no real saves show.

Output assets/tui-demo.gif

Set Shell "bash"
Set FontSize 16
Set Width 1100
Set Height 620
Set Padding 20
Set Theme "Dracula"
Set TypingSpeed 60ms

Hide
Type "cd ~/pandora-test && ./run.sh reset && clear && PANDORA_CONFIG_PATH=$HOME/pandora-test/config.toml ~/Projects/pandora/target/release/pandora-tui"
Enter
Sleep 2500ms
Show

# Dashboard, then into the launchers
Sleep 2s
Enter
Sleep 1500ms
Escape
Sleep 1500ms
Escape
Sleep 2s

# Back up every Steam game at once
Type "b"
Sleep 5s
Enter
Sleep 2s

Type "q"
Sleep 1s
