param([string]$AppRoot = (Split-Path -Parent $PSScriptRoot))
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $AppRoot).Path
$runtime = Join-Path $root 'webview2'
$exe = Join-Path $root (& "$PSScriptRoot\Version.ps1").Executable
if (!(Test-Path -LiteralPath $runtime -PathType Container)) {throw "Missing $runtime"}
$profile = Join-Path ([IO.Path]::GetTempPath()) ("wv-test-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $profile | Out-Null
$originalProfile = $env:WEBVIEW2_USER_DATA_FOLDER
$override = $env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER
try {
    $env:WEBVIEW2_USER_DATA_FOLDER = $profile
    $env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER = $null
    $app = Start-Process -FilePath $exe -ArgumentList '--smoke-test' -WindowStyle Hidden -PassThru
    $observed = $null
    $deadline = (Get-Date).AddSeconds(55)
    while (!$app.HasExited -and (Get-Date) -lt $deadline) {
        if (!$observed) {
            $observed = Get-Process -Name msedgewebview2 -ErrorAction SilentlyContinue |
                Where-Object { $_.Path -and $_.Path.StartsWith(($runtime + '\'), [StringComparison]::OrdinalIgnoreCase) -and $_.StartTime -ge $app.StartTime } |
                Select-Object -First 1 -ExpandProperty Path
        }
        Start-Sleep -Milliseconds 35
    }
    if (!$app.HasExited -or $app.ExitCode -ne 0) {throw "Application smoke test failed ($($app.ExitCode))"}
    if (!$observed) {throw 'No process observed from the portable runtime'}
    "Portable runtime verified: $observed"
} finally {
    $env:WEBVIEW2_USER_DATA_FOLDER = $originalProfile
    $env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER = $override
    Start-Sleep -Seconds 2
    $path = (Resolve-Path -LiteralPath $profile).Path
    if ($path -eq $profile -and $path.StartsWith((Join-Path ([IO.Path]::GetTempPath()) 'wv-test-')) -and !(Get-Item -LiteralPath $path).LinkType) {
        # WebView2 can release database locks after the application exits.
        for ($attempt = 0; $attempt -lt 30 -and (Test-Path -LiteralPath $path); $attempt++) {
            try {
                Remove-Item -LiteralPath $path -Recurse -Force -ErrorAction Stop
            } catch {
                if ($attempt -eq 29) { throw }
                Start-Sleep -Milliseconds 500
            }
        }
    }
}
