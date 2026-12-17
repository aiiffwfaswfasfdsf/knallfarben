# Knallfarben for ROB RUN

Color filter, crosshair and automatic stretched resolution for Windows, written in Rust.

- **Colors** use the Windows Magnification API, the same technique as the color filters in Windows.
- **Crosshair** is a click-through window in the middle of the main monitor, with 42 shapes.
- **Stretched** switches the resolution while ROB RUN is running and back afterwards.

Colors and crosshair only show while ROB RUN is in front. Keep the window open or minimized while you
play. Closing it resets everything. The program loads nothing into the game and changes no game files.
Whether a game allows overlays such as a crosshair depends on its rules.

## Build

Install Rust from https://rustup.rs, then:

    cargo build --release

The program is then at `target\release\knallfarben.exe`. It is not signed, so Windows Smart App Control
may block it. `knallfarben.exe --launch` starts ROB RUN as well and closes itself after the game.