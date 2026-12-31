param([string]$Runtime,[string]$Payload,[string]$Manifest)
$ErrorActionPreference='Stop'
$exe=Join-Path $Runtime 'msedgewebview2.exe'
$version=(Get-Item -LiteralPath $exe).VersionInfo.FileVersion
if($version -notmatch '^\d+\.\d+\.\d+\.\d+$'){throw 'Invalid runtime version'}
foreach($file in 'msedgewebview2.exe','msedge.dll'){
 $target=Join-Path $Runtime $file
 $sig=Get-AuthenticodeSignature -LiteralPath $target
 if($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation'){throw "Untrusted $file"}
 $pe=[IO.BinaryReader]::new([IO.File]::OpenRead($target))
 try{$pe.BaseStream.Position=60;$pe.BaseStream.Position=$pe.ReadInt32()+4
 if($pe.ReadUInt16() -ne 0x8664){throw "Expected x64 $file"}}finally{$pe.Dispose()}
}
if(!(Test-Path "$Runtime\icudtl.dat") -or (Get-ChildItem -LiteralPath $Runtime -Force -Recurse -Attributes ReparsePoint)){throw 'Invalid runtime layout'}
$out=[IO.File]::Open($Payload,[IO.FileMode]::CreateNew)
try{
 $entries=foreach($f in (Get-ChildItem -LiteralPath $Runtime -Recurse -File -Force|Sort-Object FullName)){
  $start=$out.Position
  $src=$f.OpenRead()
  try{
   $hash=(Get-FileHash -InputStream $src -Algorithm SHA256).Hash.ToLowerInvariant()
   $src.Position=0
   $def=[IO.Compression.DeflateStream]::new($out,[IO.Compression.CompressionLevel]::Optimal,$true)
   try{$src.CopyTo($def,1048576)}finally{$def.Dispose()}
  }finally{$src.Dispose()}
  [ordered]@{path=$f.FullName.Substring($Runtime.Length+1).Replace('\','/');size=$f.Length;packed=($out.Position-$start);sha=$hash}
 }
}finally{$out.Dispose()}
$json=ConvertTo-Json -InputObject ([ordered]@{version=$version;files=@($entries)}) -Compress -Depth 5
[IO.File]::WriteAllText($Manifest,$json,[Text.UTF8Encoding]::new($false))
Write-Host "Embedded WebView2 $version ($($entries.Count) files)"
