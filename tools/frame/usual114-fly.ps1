# 12/30: 1.1.4 with the usual (translating) renderer: v9h, its own shaders/replace; the first start compiles. Needed before 1.1.4 goes online. -Show starts nothing.
param([int]$Starts = 2, [switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
$all = (((& "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'USUAL*' }) -replace '^USUAL\s+', '') -replace 'exe=\S+', "exe=$w\fly-v9h\vodka.exe") + " LARP_LOG=info LARP_PIPELINE_WORKERS=32 LARP_SHADER_REPLACE=$v\cache\target-full-fixes\release\shader-replace"
if ($Show) { $all; return }
$s = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$w\shots-window.ps1", '-Out', "$w\usual114", '-Every', '6', '-Skip', '60', '-Max', '400', '-Process', 'larp-134-v6'
& "$l\loop.ps1" ab "first:$all" "usual:$all" -Starts $Starts -Track lap-day *> "$w\usual114.out"; if (-not $s.HasExited) { Stop-Process -Id $s.Id }
