Output docs/assets/demo.gif

Set Shell "bash"
Set FontSize 14
Set Width 1180
Set Height 640
Set Padding 16
Set WindowBar Colorful
Set BorderRadius 8
Set Theme "Catppuccin Mocha"
Set Framerate 24
Set TypingSpeed 45ms

Hide
Type "./demo/run.sh"
Enter
Sleep 1.2s
Show

# Start on recent-first view with api-auth (ready) selected.
Sleep 1.8s

# Step down to web (agy, working) to show live ANSI preview.
Type "j"
Sleep 1.4s

# Toggle sidebar sort to project grouping, then back to recent-first.
Type "s"
Sleep 1.4s
Type "s"
Sleep 0.9s

# Return to api-auth and send a prompt from the bottom bar.
Type "k"
Sleep 0.7s
Type "i"
Sleep 0.3s
Type "run auth tests and report coverage"
Sleep 0.5s
Enter
Sleep 1.6s

# Toggle full-width preview and back.
Tab
Sleep 1.4s
Tab
Sleep 0.8s

# Open spawn picker modal, cycle session and agent, then close.
Type "N"
Sleep 0.8s
Type "j"
Sleep 0.5s
Tab
Sleep 1.2s
Escape
Sleep 1.0s

Hide
Type "q"
Sleep 0.3s
