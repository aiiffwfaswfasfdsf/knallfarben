@echo off
rem Adds the one-word command "knall" to PowerShell and cmd. Works right after "git clone".
powershell.exe -NoProfile -Command "if (Get-Item -LiteralPath '%~dp0no-exe\Knallfarben.ps1' -Stream Zone.Identifier -ErrorAction SilentlyContinue) { exit 1 }"
if errorlevel 1 (
  echo Windows marked these files as downloaded from the internet, so PowerShell will not run them.
  echo Easiest fix: get the files with "git clone" instead of the ZIP download. Those are never marked.
  echo Or right-click no-exe\Knallfarben.ps1 and no-exe\Crosshair.cs ^> Properties ^> tick "Unblock".
  pause
  exit /b 1
)
powershell.exe -NoProfile -STA -ExecutionPolicy RemoteSigned -File "%~dp0no-exe\Knallfarben.ps1" -InstallCommand
pause
