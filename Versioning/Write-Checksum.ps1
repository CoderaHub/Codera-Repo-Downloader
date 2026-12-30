param([Parameter(Mandatory)][string]$Path)
$ErrorActionPreference = 'Stop'
$file = Get-Item -LiteralPath $Path
if ($file.Extension -ne '.exe') { throw 'Expected an executable' }
$digest = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText($file.FullName + '.sha256', "$digest  $($file.Name)" + [char]10, [Text.UTF8Encoding]::new($false))
