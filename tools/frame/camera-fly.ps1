# 12/30: the camera of each picture, nine scenes, LARP_PC_STEPS off and on. -Show starts nothing.
param([switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; New-Item -ItemType Directory -Force "$w\camera" | Out-Null
$line = & "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }
$all = (($line -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\fly-v8u\vodka.exe") + ' LARP_LOG=info LARP_FRAME_PACING=1'
if ($Show) { $all; return }
foreach ($s in @('off', '0'), @('on', '1')) {
    $a = "$($s[0]):$all LARP_PC_STEPS=$($s[1]) LARP_PC_TICKS_FILE=$w\camera\$($s[0]).csv"
    $p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\camera\$($s[0]).out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"other:$all`" `"$a`" -Starts 0 -Track scenes"
    "$(Get-Date -Format HH:mm:ss) $($s[0]) exit $($p.ExitCode)"; Start-Sleep 4 }
