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
try{$key=[BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes("$manifests\package-lock.json"))).Replace("-","").Substring(0,16)}finally{$sha.Dispose()}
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
 npm.cmd run tauri dev
 if($LASTEXITCODE){throw 'Dev session failed'}
 }else{
 npm.cmd run build
 if($LASTEXITCODE){throw 'Frontend build failed'}
 if($Mode -in 'Check','CheckLocal'){
 $testArgs = @('test','--offline','--locked','--manifest-path','src-tauri/Cargo.toml')
 if($Mode -eq 'Check'){ $testArgs += @('--','--include-ignored') }
 cargo @testArgs
 if($LASTEXITCODE){throw 'Tests failed'}
 }else{
 cargo build --offline --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
 if($LASTEXITCODE){throw 'Native build failed'}
 $title=$release.Executable
 if($title -ne [IO.Path]::GetFileName($title)){throw 'Invalid name'}
 Copy-Item -LiteralPath "$env:CARGO_TARGET_DIR\debug\github-release-archivist.exe" -Destination "$root\$title"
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
