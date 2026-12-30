# 12/30: LARP_PC_STEPS off and on, nine hard scenes, with the recorder. By turns: off on on off (a warm-up lap before each). -Show starts nothing.
param([switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; New-Item -ItemType Directory -Force "$w\steps" | Out-Null
$line = & "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }
$all = (($line -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\fly-v8t\vodka.exe") + ' LARP_LOG=info LARP_FRAME_PACING=1'
if ($Show) { $all; return }
foreach ($s in @('off1', '0'), @('on1', '1'), @('on2', '1'), @('off2', '0')) {
    $a = "$($s[0]):$all LARP_PC_STEPS=$($s[1]) LARP_PC_TICKS_FILE=$w\steps\$($s[0]).csv"
    $p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\steps\$($s[0]).out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"other:$all`" `"$a`" -Starts 0 -Track scenes"
    "$(Get-Date -Format HH:mm:ss) $($s[0]) exit $($p.ExitCode)"; Start-Sleep 4 }
