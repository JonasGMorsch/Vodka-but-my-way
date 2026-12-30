# 12/30: the owner sees stutters where the graph is flat: the title's ticks against the pictures, nine hard scenes, two settings of the pacing. -Show starts nothing.
param([switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; New-Item -ItemType Directory -Force "$w\ticks" | Out-Null
$line = & "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }
$all = (($line -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\fly-v8s\vodka.exe") + ' LARP_LOG=info'
if ($Show) { $all; return }
$k = 0
foreach ($s in @('free', '0'), @('even', '1')) { $k++
    $a = "$($s[0]):$all LARP_FRAME_PACING=$($s[1]) LARP_PC_TICKS_FILE=$w\ticks\$($s[0]).csv"
    $p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\ticks\$($s[0]).out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"other:$all`" `"$a`" -Starts 0 -Track scenes"
    "$(Get-Date -Format HH:mm:ss) $($s[0]) exit $($p.ExitCode)"; Start-Sleep 5 }
