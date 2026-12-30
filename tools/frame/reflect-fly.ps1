# 12/30: reflections traced on the full grid (LARP_FULL_REFLECTIONS=1, new in 1.1.4) against the half one the title has below Ultra. v9f. Numbers: scenes, a b b a. -Pics: one start each on a street at night, standing, bursts of 8 pictures. -Show starts nothing.
param([switch]$Show, [switch]$Pics, [int]$Starts = 4)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
$all = (((& "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }) -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\fly-v9f\vodka.exe") + ' LARP_LOG=info'
$sets = "half:$all LARP_FULL_REFLECTIONS=0", "full:$all LARP_FULL_REFLECTIONS=1"; if ($Show) { $sets; return }
if (-not $Pics) { & "$l\loop.ps1" ab @sets -Starts $Starts -Track scenes *> "$w\reflect.out"; return }
foreach ($i in 0, 1) {
    $n = 'half', 'full'; $o = "$w\reflect-$($n[$i])"; New-Item -ItemType Directory -Force $o | Out-Null
    $s = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$w\shots-window.ps1", '-Out', $o, '-Every', '5', '-Skip', '92', '-Max', '18', '-Burst', '8', '-Process', 'larp-134-v6'
    $p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\reflect-$($n[$i]).out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"$($sets[1 - $i])`" `"$($sets[$i])`" -Starts 0 -Track stand3n"
    if (-not $s.HasExited) { Stop-Process -Id $s.Id }; "$(Get-Date -Format HH:mm:ss) $($n[$i]) exit $($p.ExitCode)" }
