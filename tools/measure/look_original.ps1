# 12/25: the original Vodka (no changes, no switches of ours) on a track with pictures beside. Runs as bin\larp-134-v6.exe with the usual cache, as every drive.
# usage: look_original.ps1 -Tag tag [-Track t] [-Scale performance]
param([Parameter(Mandatory)][string]$Tag,[string]$Exe='larp-134-official-092.exe',[string]$Track='fast-drive-slow-day',[string]$Scale='performance')
$s='@WORK@\victory-cache\scripts'; $v='@WORK@\GTA6\PrivateBuildV6'; $b="$v\bin"
if (Get-Process larp-134-v6 -EA 0) { 'a game is running'; exit 1 }
$src='@WORK@\runners\vodka092-original\target\release\vodka.exe'
if ($Exe -eq 'larp-134-official-092.exe') { Copy-Item $src "$b\$Exe" -Force }
"original: $Exe $((Get-FileHash "$b\$Exe").Hash.Substring(0,8))"
$out="@WORK@\victory-cache\reports\look-$Tag\1-original"
$p=Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$s\shots_when_ready.ps1",'-Out',$out
& powershell -NoProfile -ExecutionPolicy Bypass -File "$b\bench-virage.ps1" -Exe "$b\$Exe" -Track $Track -Label $Tag -CacheDir "$v\cache" -ShaderReplace "$v\official\v0.9.1\shader-replace" -CleanEnv -ExtraEnv "LARP_UPSCALER_SCALE=$Scale;LARP_PIPELINE_WORKERS=32" | Select-Object -Last 4
if (-not $p.HasExited) { $null=$p.WaitForExit(5000); if (-not $p.HasExited) { Stop-Process -Id $p.Id } }
"$((Get-ChildItem $out -EA 0).Count) pictures; installed exe: $((Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0,8))"
