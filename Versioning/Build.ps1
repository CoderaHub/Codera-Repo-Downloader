param([ValidateSet("Dev","Portable","Check","CheckLocal")][string]$Mode="Check")
$ErrorActionPreference="Stop"
$root=Split-Path -Parent $PSScriptRoot
$release=& "$PSScriptRoot\Version.ps1"
$manifests=Join-Path $PSScriptRoot 'Manifests'
$env:VITE_APP_VERSION=$release.Version
$env:VITE_APP_BUILD=$release.Build
Write-Host "$($release.Product) Build $($release.Build) - $Mode"
$cache=$env:DEV_CACHE
if(!$cache){$cache=$env:SHARED_DEVCACHE_ROOT}
if(!$cache){$cache=(Get-ChildItem -LiteralPath (Split-Path (Split-Path $root)) -Directory -Filter '*DevCache'|Where-Object {Test-Path -LiteralPath (Join-Path $_.FullName 'rust\cargo')}|Select-Object -First 1).FullName}
if(!$cache -or !(Test-Path -LiteralPath "$cache\rust\cargo")){throw 'Set DEV_CACHE to the shared cache.'}
$env:CARGO_HOME="$cache\rust\cargo"
$env:CARGO_TARGET_DIR="$cache\rust\target-archivist"
$env:npm_config_cache="$cache\node\npm-cache"
$env:NODE_COMPILE_CACHE="$cache\node\node-compile-cache"
$sha=[Security.Cryptography.SHA256]::Create()
# Keep the original dependency cache key on app-only version bumps.
# Only the two root package identities are normalized. Dependency versions still invalidate it.
$lock=[IO.File]::ReadAllText("$manifests\package-lock.json")
$identity=[regex]'("name":\s*"github-release-archivist",\s*"version":\s*)"[^"]*"'
if($identity.Matches($lock).Count -ne 2){throw 'Unexpected root package identity'}
$lock=$identity.Replace($lock,'$1"0.0.1"')
try{$key=[BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($lock))).Replace("-","").Substring(0,16)}finally{$sha.Dispose()}
$deps="$cache\node\archivist-$key"
$base=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
if($base.StartsWith("$root\",[StringComparison]::OrdinalIgnoreCase)){throw "TEMP must be outside the project"}
# Leave room for Git for Windows to address deeply nested mirror objects.
$session=Join-Path $base ("gra-"+[guid]::NewGuid().ToString("N").Substring(0,16))
New-Item -Type Directory -Path $session | Out-Null
$work=Join-Path $session "app"
$env:TEMP=$env:TMP=Join-Path $session "tmp"
New-Item -ItemType Directory -Path $env:TEMP -Force|Out-Null
New-Item -Type Directory -Path $work | Out-Null
Push-Location -LiteralPath $work
try{
 # Recreate the standard Tauri layout only in the isolated build session.
 foreach($item in 'index.html','vite.config.ts','tsconfig.json','src','public'){
  Copy-Item -LiteralPath "$root\Frontend\$item" -Destination $work -Recurse
 }
 New-Item -Type Directory -Path "$work\src-tauri" | Out-Null
 foreach($item in 'src','icons','capabilities','build.rs'){
  Copy-Item -LiteralPath "$root\Backend\$item" -Destination "$work\src-tauri" -Recurse
 }
 Copy-Item -LiteralPath "$manifests\package.json","$manifests\package-lock.json" -Destination $work
 Copy-Item -LiteralPath "$manifests\Cargo.toml","$manifests\Cargo.lock","$manifests\tauri.conf.json" -Destination "$work\src-tauri"
 if(!(Test-Path -LiteralPath "$deps\node_modules")){
 if(Test-Path -LiteralPath $deps){throw 'Incomplete cache, use a fresh dependency directory'}
 npm.cmd ci --prefer-offline --no-audit --no-fund
 if($LASTEXITCODE){throw 'Dependency setup failed'}
 New-Item -Type Directory -Path $deps|Out-Null
 if(Test-Path node_modules/.package-lock.json){Move-Item -LiteralPath node_modules/.package-lock.json -Destination "$work\install-lock.json"}
 Move-Item -LiteralPath "$work\node_modules" -Destination "$deps\node_modules"
 }
 New-Item -ItemType Junction -Path "$work\node_modules" -Target "$deps\node_modules"|Out-Null
 if($Mode -eq 'Dev'){
 if(!$env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER -and (Test-Path -LiteralPath "$root\webview2\msedgewebview2.exe")){$env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER=(Resolve-Path -LiteralPath "$root\webview2").Path}
 # Keep localhost:1420 as the persistent WebView origin whenever available.
 # Never let Tauri connect to another development server on a busy port.
 $listeners=[Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties().GetActiveTcpListeners()
 $port=1420
 while($port -in $listeners.Port){$port++}
 if($port -ne 1420){Write-Host "Port 1420 busy. Using localhost:$port with separate development preferences."}
 # Windows locks a running executable. Give concurrent dev sessions distinct
 # binary names without duplicating the shared dependency cache.
 $manifest=Join-Path $work 'src-tauri\Cargo.toml'
 $cargo=[IO.File]::ReadAllText($manifest)
 if($port -ne 1420 -or (Get-Process -Name github-release-archivist -ErrorAction SilentlyContinue)){
   $bin="github-release-archivist-dev-$port"
   $cargo += [Environment]::NewLine + "[[bin]]" + [Environment]::NewLine + "name = '$bin'" + [Environment]::NewLine + "path = 'src/main.rs'" + [Environment]::NewLine
 }
 [IO.File]::WriteAllText($manifest,$cargo)
 $vite=Join-Path $work 'package.json'
 $tauri=Join-Path $work 'src-tauri\tauri.conf.json'
 $script=[IO.File]::ReadAllText($vite).Replace('vite --port 1420 --strictPort',"vite --host localhost --port $port --strictPort")
 $config=[IO.File]::ReadAllText($tauri).Replace('http://localhost:1420',"http://localhost:$port")
 if(!$script.Contains("--port $port ") -or !$config.Contains("http://localhost:$port")){throw 'Development URL mismatch'}
 [IO.File]::WriteAllText($vite,$script)
 [IO.File]::WriteAllText($tauri,$config)
 npm.cmd run tauri dev
 if($LASTEXITCODE){throw 'Dev session failed'}
 }else{
 npm.cmd run build
 if($LASTEXITCODE){throw 'Frontend build failed'}
 if($Mode -in 'Check','CheckLocal'){
 # The online suite can stay open while GitHub waits for a quota reset.
 # Link a separate local test harness in the same Cargo cache on Windows.
 if($Mode -eq 'CheckLocal'){
   $manifest=Join-Path $work 'src-tauri\Cargo.toml'
   $localBin="[[bin]]" + [Environment]::NewLine + "name = 'github-release-archivist-local-tests'" + [Environment]::NewLine + "path = 'src/main.rs'"
   [IO.File]::AppendAllText($manifest,[Environment]::NewLine + $localBin + [Environment]::NewLine)
 }
 $testArgs = @('test','--offline','--locked','--manifest-path','src-tauri/Cargo.toml')
 if($Mode -eq 'Check'){ $testArgs += @('--','--include-ignored') }
 cargo @testArgs
 if($LASTEXITCODE){throw 'Tests failed'}
 }else{
 $payload="$work\runtime.bin"
 & "$PSScriptRoot\Pack-Runtime.ps1" -Runtime "$root\webview2" -Payload $payload -Manifest "$work\src-tauri\src\runtime.json"
 cargo build --release --offline --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol,portable
 if($LASTEXITCODE){throw 'Native build failed'}
 $title=$release.Executable
 if($title -ne [IO.Path]::GetFileName($title)){throw 'Invalid name'}
 $candidate=Join-Path $work $title
 Copy-Item -LiteralPath "$env:CARGO_TARGET_DIR\release\github-release-archivist.exe" -Destination $candidate
 $to=[IO.File]::Open($candidate,[IO.FileMode]::Append)
 try{$from=[IO.File]::OpenRead($payload);try{$from.CopyTo($to)}finally{$from.Dispose()}}finally{$to.Dispose()}
 & "$PSScriptRoot\Test-Portable.ps1" -AppRoot $work
 Copy-Item -LiteralPath $candidate -Destination "$root\$title" -Force
 & "$PSScriptRoot\Write-Checksum.ps1" -Path "$root\$title"
 }
 }
}finally{
 Pop-Location
 $env:TEMP=$env:TMP=$base
 # Vite and the Windows linker can briefly hold handles after Tauri exits.
 for($attempt=0;$attempt -lt 30;$attempt++){
  try{
   if(!(Test-Path -LiteralPath $session)){break}
   if((Resolve-Path -LiteralPath $session).Path -ne $session -or !$session.StartsWith($base) -or (Get-Item -LiteralPath $session).LinkType){throw "Unexpected session path"}
   $link=Get-Item -LiteralPath "$work\node_modules" -ErrorAction SilentlyContinue
   if($link.LinkType -eq "Junction"){[IO.Directory]::Delete($link.FullName)}
   Remove-Item -LiteralPath $session -Recurse -Force -ErrorAction Stop
   break
  }catch{
   if($attempt -eq 29){Write-Warning "Could not clean $session : $_";break}
   Start-Sleep -Milliseconds 500
  }
 }
}
