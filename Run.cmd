@echo off
setlocal
cd /d "%~dp0"
if /i "%~1"=="dev" goto dev
if /i "%~1"=="test" (
  powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Build.ps1" -Mode Check
  exit /b
)
if not exist "GitHub Release Archivist v0.0.1 Build 26122505.exe" goto dev
start "" "%~dp0GitHub Release Archivist v0.0.1 Build 26122505.exe"
exit /b
:dev
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Build.ps1" -Mode Dev
if errorlevel 1 pause
