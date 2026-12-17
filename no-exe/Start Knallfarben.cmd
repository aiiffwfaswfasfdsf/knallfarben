@echo off
rem Starts Knallfarben without any EXE, so Windows Smart App Control does not block it.
powershell.exe -NoProfile -Command "if (Get-Item -LiteralPath '%~dp0Knallfarben.ps1' -Stream Zone.Identifier -ErrorAction SilentlyContinue) { exit 1 }"
if errorlevel 1 (
  echo Windows marked these files as downloaded from the internet, so PowerShell will not run them.
  echo Fix: right-click Knallfarben.ps1 ^> Properties ^> tick "Unblock" ^> OK. Do the same for Crosshair.cs.
  echo Then start this file again.
  pause
  exit /b 1
)
start "" powershell.exe -NoProfile -STA -WindowStyle Hidden -ExecutionPolicy RemoteSigned -File "%~dp0Knallfarben.ps1"