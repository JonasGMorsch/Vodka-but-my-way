# 12/30: the long drive (7 laps, info log) of one build. -Name v9g [-More "LARP_X=1"] [-Track laps]. -Show starts nothing.
param([Parameter(Mandatory)][string]$Name, [string]$More = '', [string]$Track = 'laps', [switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; if (-not (Test-Path "$w\fly-$Name\vodka.exe")) { throw "missing: $Name" }
$all = ((((& "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }) -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\fly-$Name\vodka.exe") + " LARP_LOG=info $More").Trim(); if ($Show) { $all; return }
& "$l\loop.ps1" ab "other:$all" "${Name}:$all" -Starts 0 -Track $Track *> "$w\long-$Name.out"
