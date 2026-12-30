# 12/30: 1. v8r with our probe rays and with PengVIn's shape of them, the card timed by program; 2. the fork with 1.1.4 against the fork. -Show starts nothing.
param([switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
$line = & "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }
$all = (($line -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\fly-v8r\vodka.exe") + ' LARP_LOG=info LARP_PC_RENDER_TIMES=1 LARP_PC_RENDER_TIMES_NAMED=400'
$sets = "ours:$all", "probes:$all LARP_PC_RENDER_SWAP=$v\bin\direct\wide-nospill-probes"
if ($Show) { $sets; & "$w\v114-fly.ps1" -Show; return }
"$(Get-Date -Format HH:mm:ss) v8r and the probes"; & "$l\loop.ps1" ab @sets -Starts 4 -Track lap-day *> "$w\probes.out"
[GC]::Collect(); [GC]::WaitForPendingFinalizers(); Start-Sleep 15; "$(Get-Date -Format HH:mm:ss) 1.1.4"; & "$w\v114-fly.ps1"; "$(Get-Date -Format HH:mm:ss) done"
