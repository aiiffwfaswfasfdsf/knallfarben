KNALLFARBEN - no-EXE version

This version is NOT blocked by Windows Smart App Control, because it does not ship its own EXE.
It runs through powershell.exe, which is signed by Microsoft. Same program as the Rust version.

START
- "Start Knallfarben.cmd" starts just the app.
- "Start ROB RUN with Knallfarben.cmd" starts ROB RUN and the app together.
Keep both .cmd files next to Knallfarben.ps1. If you downloaded this from the internet, right-click
Knallfarben.ps1 and Crosshair.cs > Properties > tick "Unblock" first (the .cmd files tell you if this is needed). A black window flashes up briefly, that is normal.

ONE-WORD COMMAND
Double-click "Install command.cmd" once. Then open a new PowerShell window and type:
  knall       starts ROB RUN together with Knallfarben
  knall app   starts only Knallfarben
(It adds a small knall.cmd to %USERPROFILE%\bin and puts that folder on your PATH.
To remove it, delete the bin folder and its entry in your user PATH.)

HOW IT WORKS
Colors and crosshair only show while ROB RUN is in front. Stretched turns on when ROB RUN
starts and off when the game is closed. Keep the window open or minimized while you play.
Closing it resets everything. The program loads nothing into the game and changes no game files.