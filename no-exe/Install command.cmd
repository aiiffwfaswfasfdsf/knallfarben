@echo off
rem Adds the one-word command "knall" to PowerShell and cmd.
powershell.exe -NoProfile -Command "if (Get-Item -LiteralPath '%~dp0Knallfarben.ps1' -Stream Zone.Identifier -ErrorAction SilentlyContinue) { exit 1 }"
if errorlevel 1 (
  echo Windows marked these files as downloaded from the internet, so PowerShell will not run them.
  echo Fix: right-click Knallfarben.ps1 ^> Properties ^> tick "Unblock" ^> OK. Do the same for Crosshair.cs.
  echo Then start this file again.
  pause
  exit /b 1
)
powershell.exe -NoProfile -STA -ExecutionPolicy RemoteSigned -File "%~dp0Knallfarben.ps1" -InstallCommand
pause
