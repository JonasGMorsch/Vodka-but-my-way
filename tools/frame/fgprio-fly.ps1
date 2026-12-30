# 12/30: XeSS' queue at a high rank (as played) against a normal one (LARP_XEFG_QUEUE_PRIORITY=normal), v9g, lap-day, by turns. -Show starts nothing.
param([int]$Starts = 6, [switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
$all = ((& "$w\long-fly.ps1" -Name v9g -Show) -join ' ').Trim(); $a = "high:$all"; $b = "normal:$all LARP_XEFG_QUEUE_PRIORITY=normal"
if ($Show) { $a; $b; return }
& "$l\loop.ps1" ab $a $b -Starts $Starts -Track lap-day *> "$w\fgprio.out"
