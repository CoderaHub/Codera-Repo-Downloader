param([switch]$Sync)
$ErrorActionPreference = 'Stop'
$metadata = Get-Content -LiteralPath "$PSScriptRoot\Version.json" -Raw | ConvertFrom-Json
$version = $metadata.version
$build = $metadata.build
if ($version -isnot [string] -or $version -notmatch '^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\z') {
    throw 'Expected a version such as 0.0.1 in Version.json'
}
if ($build -isnot [string] -or $build -notmatch '^[0-9]{6}(0[1-9]|[1-9][0-9])\z') {
    throw 'Expected a YYMMDDNN build with sequence 01-99 in Version.json'
}
[void][datetime]::ParseExact(('20' + $build.Substring(0,6)), 'yyyyMMdd', [Globalization.CultureInfo]::InvariantCulture)
$display=$version
if($metadata.channel){
 if($metadata.channel -cnotmatch '^Alpha-([0-9]{2})$'){throw 'Invalid channel'}
 $display="$version $($metadata.channel)"
 $version="$version-alpha.$([int]$Matches[1])"
}
$product = "GitHub Release Archivist v$display"

# Match only this package. Keep lockfile formatting and all dependency versions intact.
$updates = @{}
function Set-ManifestValue($file, [regex]$pattern, $value, $count = 1) {
    $path = Join-Path "$PSScriptRoot\Manifests" $file
    $text = if ($updates.ContainsKey($path)) { $updates[$path] } else { [IO.File]::ReadAllText($path) }
    if ($pattern.Matches($text).Count -ne $count) { throw "Unexpected version fields in $file" }
    $updated = $pattern.Replace($text, [Text.RegularExpressions.MatchEvaluator]{ param($m) $m.Groups[1].Value + '"' + $value + '"' })
    if ($updated -cne $text) { $updates[$path] = $updated }
}
Set-ManifestValue 'package.json' '(?m)^(  "version":\s*)"[^"]*"' $version
Set-ManifestValue 'package-lock.json' '("name":\s*"github-release-archivist",\s*"version":\s*)"[^"]*"' $version 2
foreach ($file in 'Cargo.toml','Cargo.lock') {
    Set-ManifestValue $file '(?m)^(name\s*=\s*"github-release-archivist"\s+version\s*=\s*)"[^"]*"' $version
}
Set-ManifestValue 'tauri.conf.json' '(?m)^(  "version":\s*)"[^"]*"' $version
Set-ManifestValue 'tauri.conf.json' '(?m)^([ \t]*"(?:productName|title)":\s*)"[^"]*"' $product 2
if ($updates.Count -and !$Sync) {
    throw 'Version mismatch. Run Versioning\Version.ps1 -Sync and review the manifest changes.'
}
foreach ($path in $updates.Keys) {
    [IO.File]::WriteAllText($path, $updates[$path])
}
[pscustomobject]@{
    Version = $display
    Build = $build
    Product = $product
    Executable = "$product Build $build.exe"
}
