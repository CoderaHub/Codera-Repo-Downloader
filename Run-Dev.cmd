@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "mode=Dev"
if "%~1"=="" goto launch
if /i "%~1"=="dev" goto launch
if /i "%~1"=="test" (
  set "mode=Check"
  goto launch
)
if /i "%~1"=="test-local" (
  set "mode=CheckLocal"
  goto launch
)
echo Usage: Run-Dev.cmd [dev^|test^|test-local]
exit /b 2

:launch
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Versioning\Build.ps1" -Mode %mode%
exit /b %errorlevel%
