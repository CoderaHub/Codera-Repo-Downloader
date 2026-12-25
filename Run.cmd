@echo off
setlocal
cd /d "%~dp0"
if /i "%~1"=="dev" goto dev
if /i "%~1"=="test" (
  "GitHub Release Archivist v0.0.1 B26.12.25.04.exe" --smoke-test
  exit /b
)
if not exist "GitHub Release Archivist v0.0.1 B26.12.25.04.exe" goto dev
start "" "%~dp0GitHub Release Archivist v0.0.1 B26.12.25.04.exe"
exit /b
:dev
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Build.ps1" -Mode Dev
if errorlevel 1 pause
