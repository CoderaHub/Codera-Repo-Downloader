@echo off
setlocal
cd /d "%~dp0"
if /i "%~1"=="dev" goto dev
if /i "%~1"=="test" (
  "GitHub Release Archivist.exe" --smoke-test
  exit /b
)
if not exist "GitHub Release Archivist.exe" goto dev
start "" "%~dp0GitHub Release Archivist.exe"
exit /b
:dev
if not defined DEV_CACHE set "DEV_CACHE=%~dp0..\..\DevCache"
if not exist "%DEV_CACHE%\rust\cargo" (
 echo Set DEV_CACHE to the shared dependency directory.
 pause
 exit /b 1
)
set "CARGO_HOME=%DEV_CACHE%\rust\cargo"
set "CARGO_TARGET_DIR=%DEV_CACHE%\rust\target"
set "npm_config_cache=%DEV_CACHE%\node\npm-cache"
set "NODE_COMPILE_CACHE=%DEV_CACHE%\node\node-compile-cache"
if not exist Work-Space mkdir Work-Space
set "TEMP=%CD%\Work-Space"
set "TMP=%TEMP%"
if not exist node_modules call npm.cmd ci
if errorlevel 1 goto failed
call npm.cmd run tauri dev
if not errorlevel 1 exit /b
:failed
pause
exit /b 1

