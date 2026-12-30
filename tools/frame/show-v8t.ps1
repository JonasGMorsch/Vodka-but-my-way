# 12/30: v8t (fat LTO) with LARP_PC_STEPS=1 for the owner's eyes: nine hard scenes, then the long drive (also its 3+ minutes before it becomes the normal build). -Show starts nothing.
param([switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; New-Item -ItemType Directory -Force "$w\show" | Out-Null
$line = & "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }
$all = (($line -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\full-v8t\vodka.exe") + ' LARP_LOG=info LARP_FRAME_PACING=1 LARP_PC_STEPS=1'
if ($Show) { $all; return }
foreach ($t in 'scenes', 'laps') {
    $p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\show\$t.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"other:$all`" `"on:$all LARP_PC_TICKS_FILE=$w\show\$t.csv`" -Starts 0 -Track $t"
    "$(Get-Date -Format HH:mm:ss) $t exit $($p.ExitCode)"; Start-Sleep 4 }
