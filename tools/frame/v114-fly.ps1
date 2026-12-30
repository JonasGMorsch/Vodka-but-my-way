# 12/30: the fork with Vodka Continued 1.1.4 (pull request 1) against the fork as it is, Radeon native renderer, play switches, 2.30 GHz. Nobody at the PC. -Show starts nothing.
param([switch]$Show, [int]$Starts = 4)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
foreach ($n in 'vmain2', 'v114b') { if (-not (Test-Path "$w\fly-$n\vodka.exe")) { throw "missing: $n" } }
$line = & "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }
$all = $line -replace '^NATIVE\s+', ''
$sets = 'vmain2', 'v114b' | ForEach-Object { "${_}:" + ($all -replace 'exe=\S+', "exe=$w\fly-$_\vodka.exe") + ' LARP_LOG=info' }
if ($Show) { $sets; return }
& "$l\loop.ps1" ab @sets -Starts $Starts -Track lap-day *> "$w\v114.out"
