param([string]$AppRoot = (Split-Path -Parent $PSScriptRoot))
$ErrorActionPreference='Stop'
$name=(& "$PSScriptRoot\Version.ps1").Executable
$base=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$test=Join-Path $base ("gra-single-"+[guid]::NewGuid())
$bin=Join-Path $test 'bin'
$exe=Join-Path $bin $name
$saved=@{}
foreach($key in 'TEMP','TMP','LOCALAPPDATA','WEBVIEW2_BROWSER_EXECUTABLE_FOLDER','WEBVIEW2_USER_DATA_FOLDER'){
 $saved[$key]=[Environment]::GetEnvironmentVariable($key)
}
function Invoke-PortableCheck([string]$Label){
 $child=Start-Process -FilePath $exe -WorkingDirectory $bin -ArgumentList '--smoke-test' -WindowStyle Hidden -PassThru
 $end=(Get-Date).AddSeconds(150)
 $seen=$null
 while(!$child.HasExited -and (Get-Date) -lt $end){
  if(!$seen){
   $seen=Get-Process -Name msedgewebview2 -ErrorAction SilentlyContinue | Where-Object {$_.Path -and $_.Path.StartsWith("$test\local\GitHubReleaseArchivist\Runtime\",[StringComparison]::OrdinalIgnoreCase)}|Select-Object -First 1 -ExpandProperty Path
  }
  Start-Sleep -Milliseconds 50
 }
 if(!$child.HasExited){$child.Kill();throw 'Portable test timed out'}
 $child.WaitForExit()
 if($child.ExitCode -ne 0 -or !$seen){throw "$Label failed ($($child.ExitCode)) $seen"}
 Write-Host "$Label passed using $seen"
 Start-Sleep -Seconds 2
 return (Split-Path $seen)
}
New-Item -ItemType Directory -Path $bin,"$test\local" |Out-Null
try{
 Copy-Item -LiteralPath (Join-Path $AppRoot $name) -Destination $exe
 $env:LOCALAPPDATA="$test\local"
 $env:TEMP=$env:TMP=$test
 $env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER=$null
 $env:WEBVIEW2_USER_DATA_FOLDER="$test\profile"
 $runtime=Invoke-PortableCheck 'First launch'
 $file=Join-Path $runtime 'icudtl.dat'
 $hash=(Get-FileHash -LiteralPath $file).Hash
 $created=(Get-Item -LiteralPath $file).CreationTimeUtc
 $partial="$runtime.partial"
 New-Item -ItemType Directory -Path $partial|Out-Null
 [IO.File]::WriteAllText("$partial\interrupted","incomplete")
 $again=Invoke-PortableCheck 'Reuse and interrupted extraction'
 if($again -ne $runtime -or (Test-Path $partial) -or (Get-Item -LiteralPath $file).CreationTimeUtc -ne $created){throw 'Cache reuse failed'}
 [IO.File]::WriteAllText($file,"corrupt")
 $fixed=Invoke-PortableCheck 'Offline payload repair'
 if($fixed -ne $runtime -or (Get-FileHash -LiteralPath $file).Hash -ne $hash){throw 'Repair failed'}
}finally{
 foreach($key in $saved.Keys){[Environment]::SetEnvironmentVariable($key,$saved[$key])}
 if((Resolve-Path -LiteralPath $test).Path -eq $test -and $test.StartsWith((Join-Path $base 'gra-single-')) -and !(Get-Item -LiteralPath $test).LinkType){
  for($i=0;$i -lt 20 -and (Test-Path -LiteralPath $test);$i++){
   try{Remove-Item -LiteralPath $test -Recurse -Force}catch{if($i -eq 19){throw};Start-Sleep -Milliseconds 500}
  }
 }
}
