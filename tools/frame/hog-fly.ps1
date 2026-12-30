# 12/30: the long stops when another program takes the card's memory: asis against first (LARP_PC_FILES_GO_FIRST=1), a b b a, two laps each start, v9e. -Show starts nothing.
param([switch]$Show, [int]$Starts = 4, [string]$Track = 'laps2', [int]$MiB = 3000, [string]$Out = 'hog')
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; if (-not (Test-Path "$w\fly-v9e\vodka.exe")) { throw 'missing: v9e' }
$all = (((& "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }) -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\fly-v9e\vodka.exe") + ' LARP_LOG=info'
$sets = "asis:$all LARP_PC_FILES_GO_FIRST=0", "first:$all LARP_PC_FILES_GO_FIRST=1"; if ($Show) { $sets; return }
if ($MiB) { $h = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$w\hog-watch.ps1", '-Until', $PID, '-MiB', $MiB }
& "$l\loop.ps1" ab @sets -Starts $Starts -Track $Track *> "$w\$Out.out"
