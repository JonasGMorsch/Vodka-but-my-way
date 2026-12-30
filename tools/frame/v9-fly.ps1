# 12/30: the play version on 1.1.4 (v9a) against the same with two fixes of 1.1.4's native renderer (v9b: heaps, mappings), nine hard scenes. -Show starts nothing.
param([switch]$Show, [int]$Starts = 4, [string]$Track = 'scenes')
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
foreach ($n in 'v9a', 'v9b') { if (-not (Test-Path "$w\fly-$n\vodka.exe")) { throw "missing: $n" } }
$all = (& "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }) -replace '^NATIVE\s+', ''
$sets = 'v9a', 'v9b' | ForEach-Object { "${_}:" + ($all -replace 'exe=\S+', "exe=$w\fly-$_\vodka.exe") + ' LARP_LOG=info' }
if ($Show) { $sets; return }
& "$l\loop.ps1" ab @sets -Starts $Starts -Track $Track *> "$w\v9.out"
