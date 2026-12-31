$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
function Check-PathPart([string]$part) {
    if (!$part -or $part -match '[\\/:*?"<>|\x00-\x1f\[\]]|[. ]$|^(con|prn|aux|nul|com[0-9]|lpt[0-9])(\.|$)|^(\.git|\.cache|\.archivist)(\.|$)') {
        throw "Unsupported Windows path component: $part"
    }
}
function Check-Link([string]$path) {
    if ([IO.File]::GetAttributes($path) -band [IO.FileAttributes]::ReparsePoint) { throw 'Linked paths are not supported' }
}
function Ensure-Directory([string]$path) {
    [void][IO.Directory]::CreateDirectory($path)
    Check-Link $path
}
function Check-File($path, $file) {
    Check-Link $path
    if ((Get-Item -Force -LiteralPath $path).Length -ne $file.size) { throw "Size mismatch: $($file.rfilename)" }
    if (!$file.lfs.sha256) {
        $hash = [Security.Cryptography.SHA1]::Create()
        $stream = [IO.File]::OpenRead($path)
        try {
            $header = [Text.Encoding]::ASCII.GetBytes("blob $($file.size)" + [char]0)
            [void]$hash.TransformBlock($header,0,$header.Length,$header,0)
            $digest = [BitConverter]::ToString($hash.ComputeHash($stream)).Replace('-','')
            if ($digest -ne $file.blobId) { throw "Blob mismatch: $($file.rfilename)" }
        } finally { $stream.Dispose(); $hash.Dispose() }
    }
    if ($file.lfs.sha256 -and (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $file.lfs.sha256) {
        throw "Checksum mismatch: $($file.rfilename)"
    }
}
try {
    $q = $env:ARCHIVIST_HUB | ConvertFrom-Json
    Remove-Item Env:ARCHIVIST_HUB
    if ($q.token) {
        if ($q.token -cnotmatch '^hf_[A-Za-z0-9]+$') { throw 'Invalid access token format' }
        $env:HF_TOKEN = $q.token
        Remove-Item Env:HF_HUB_DISABLE_IMPLICIT_TOKEN -ErrorAction SilentlyContinue
    }
    $headers = @{}
    if ($env:HF_TOKEN) {
        if ($env:HF_TOKEN -match '[\r\n]') { throw 'Invalid access token' }
        $headers.Authorization = "Bearer $env:HF_TOKEN"
    }
    if ($q.url.Trim().TrimEnd('/') -cnotmatch '^https://huggingface\.co/(?:(datasets|spaces)/)?([\w.-]+)/([\w.-]+)(?:/tree/([\w.-]+))?$') { throw 'Expected a Hugging Face repository URL' }
    $kind = $Matches[1]
    $owner = $Matches[2]
    $name = $Matches[3]
    $branch = $Matches[4]
    if (!$kind) { $kind = 'models' }
    if (!$branch) { $branch = 'main' }
    if ($q.revision) { $branch = $q.revision }
    foreach ($part in $owner,$name,$branch) { Check-PathPart $part }
    $repo = "$owner/$name"
    $prefix = if ($kind -eq 'models') { '' } else { "$kind/" }
    $hub = 'https://huggingface.co'
    $info = Invoke-RestMethod -Headers $headers "$hub/api/$kind/$repo/revision/$($branch)?blobs=true" -TimeoutSec 60
    $sha = $info.sha
    if ($sha -notmatch '^[a-f0-9]{40}$') { throw 'Invalid revision' }
    $files = @($info.siblings | Where-Object {
        $path = $_.rfilename
        (!$q.file -or $path -ceq $q.file) -and (!$q.include -or $path -clike $q.include) -and (!$q.exclude -or $path -cnotlike $q.exclude)
    })
    if (!$files.Count) { throw 'No matching files' }
    $total = 0L
    $seen = @{}
    foreach ($f in $files) {
        foreach ($part in $f.rfilename.Split('/')) { Check-PathPart $part }
        if ($seen.ContainsKey($f.rfilename) -or $null -eq $f.size) { throw 'Conflicting names or missing size' }
        $seen[$f.rfilename] = 1
        $total += $f.size
    }
    $hf = Get-Command hf.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (!$q.download) {
        [Console]::WriteLine((@{sha=$sha; bytes=$total; count=$files.Count; hf=[bool]$hf; folder="$kind\$owner\$name\$sha"; sample=@($files | Select-Object -First 80 -ExpandProperty rfilename)} | ConvertTo-Json -Compress))
        exit 0
    }
    if ($q.revision -cne $sha) { throw 'Preview the selected revision first' }
    if ($q.cli -and !$hf) { throw 'hf.exe not found' }
    $root = $q.dir
    if ($root -notmatch '^[A-Za-z]:\\' -or ![IO.Directory]::Exists($root)) { throw 'Select a local folder' }
    Check-Link $root
    foreach ($part in $kind,$owner,$name,$sha) {
        $root = [IO.Path]::Combine($root,$part)
        Ensure-Directory $root
    }
    $stage = Join-Path $root '.archivist'
    Ensure-Directory $stage
    $curl = "$env:SystemRoot\System32\curl.exe"
    $done = 0L
    $index = 0
    foreach ($f in $files) {
        [Console]::WriteLine("@$done")
        $done += $f.size
        $index++
        $rel = $f.rfilename
        [Console]::WriteLine("[$index/$($files.Count)] $rel")
        $dst = $root
        $parts = $rel.Split('/')
        for ($i=0; $i -lt $parts.Length-1; $i++) {
            $dst = [IO.Path]::Combine($dst,$parts[$i])
            Ensure-Directory $dst
        }
        $dst = [IO.Path]::Combine($dst,$parts[-1])
        if ([IO.File]::Exists($dst)) { Check-File $dst $f; continue }
        if ([IO.DriveInfo]::new($root.Substring(0,3)).AvailableFreeSpace -lt $f.size) { throw 'Insufficient disk space' }
        if ($q.cli) {
            $tmp = Join-Path $stage 'cli'
            Ensure-Directory $tmp
            $incomplete = Join-Path $tmp ('.cache\huggingface\download\' + $rel)
            [Console]::WriteLine("#$($done-$f.size)|$incomplete")
            & $hf.Source download $repo --repo-type ($kind.TrimEnd('s')) --revision $sha --local-dir $tmp --include $rel > $null
            if ($LASTEXITCODE) { throw "hf failed ($LASTEXITCODE)" }
            $partial = [IO.Path]::Combine($tmp,$rel)
        } else {
            $key = $f.blobId
            if ($key -notmatch '^[a-f0-9]{40}$') { throw 'Invalid blob ID' }
            $partial = Join-Path $stage "$key.part"
            $encoded = ($parts | ForEach-Object { [uri]::EscapeDataString($_) }) -join '/'
            if ([IO.File]::Exists($partial)) { Check-Link $partial }
            if (![IO.File]::Exists($partial) -or (Get-Item -LiteralPath $partial).Length -lt $f.size) {
                [Console]::WriteLine("#$($done-$f.size)|$partial")
                $options = @('-q','--fail','--silent','--location','--proto','=https','--connect-timeout','30','--retry','2','--continue-at','-','--output',$partial,"$hub/$prefix$repo/resolve/$sha/$encoded")
                if ($headers.Authorization) {
                    # curl 8.3+ expands the private environment value internally.
                    & $curl @options --variable '%HF_TOKEN' --expand-header 'Authorization: Bearer {{HF_TOKEN}}'
                } else {
                    & $curl @options
                }
                if ($LASTEXITCODE) { throw "curl failed ($LASTEXITCODE): $rel" }
            }
        }
        Check-File $partial $f
        [IO.File]::Move($partial,$dst)
    }
    [Console]::WriteLine("@$done")
    [Console]::WriteLine("OK $root")
} catch {
    $message = $_.Exception.Message
    if ($env:HF_TOKEN) { $message = $message.Replace($env:HF_TOKEN,'***') }
    [Console]::WriteLine("Error: $message")
    exit 1
}