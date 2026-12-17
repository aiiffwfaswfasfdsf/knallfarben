# Knallfarben for ROB RUN

Color filter, crosshair and automatic stretched resolution for Windows.

Colors use the Windows Magnification API (the same technique as the color filters in Windows), the
crosshair is a click-through window in the middle of the main monitor with 42 shapes, and stretched
switches the resolution while ROB RUN is running and back afterwards. The program loads nothing into
the game and changes no game files. Whether a game allows overlays such as a crosshair depends on its rules.

## Which version to use

- **no-EXE version** (folder [`no-exe`](no-exe)) — **not blocked by Windows Smart App Control**, because
  it has no EXE of its own and runs through Windows' own signed `powershell.exe`. Just run a `.cmd` file.
- **Rust version** — ready-built [download/knallfarben.exe](download/knallfarben.exe), or build it yourself. A single `knallfarben.exe`. It is not signed, so Smart App Control may
  block it. Build it with `cargo build --release`; the result is `target\release\knallfarben.exe`.
  `knallfarben.exe --launch` starts ROB RUN as well.

**One-word command:** run `Install command.cmd` (in `no-exe`) once. After that, typing `knall` in a new PowerShell window starts ROB RUN together with Knallfarben, and `knall app` starts only the app.

An unsigned EXE can only pass Smart App Control if it is signed with a certificate from the Microsoft
Trusted Root Program, or if the feature is turned off. The no-EXE version avoids the problem entirely.

## Build the Rust version

Install Rust from https://rustup.rs, then `cargo build --release`.