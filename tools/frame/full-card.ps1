# 12/30: the long stops of play: nine scenes with a full card (LARP_PC_HOLD_MIB=1800: 13.0 -> about 14.8 of 14.2 GB, as in play); v9c with the memory in the line of a stop.
# keep = LARP_PC_SPARES_WHEN_SHORT=1. -Show starts nothing.
param([switch]$Show, [int]$Hold = 3400, [int]$Starts = 4, [string]$Track = 'scenes')
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
if (-not (Test-Path "$w\fly-v9c\vodka.exe")) { throw 'missing: v9c' }
$all = ((& "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }) -replace '^NATIVE\s+', '' -replace 'exe=\S+', "exe=$w\fly-v9c\vodka.exe") + ' LARP_LOG=info LARP_PC_HOLD_MIB=' + $Hold
$sets = "asis:$all LARP_PC_SPARES_WHEN_SHORT=0", "keep:$all LARP_PC_SPARES_WHEN_SHORT=1"
if ($Show) { $sets; return }
& "$l\loop.ps1" ab @sets -Starts $Starts -Track $Track *> "$w\full-card.out"
