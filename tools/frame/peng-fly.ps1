# 12/30: v9h with our programs (bin\direct\wide-nospill) against the folder with PengVIn's forms in it, the card timed by program, lap-day, by turns. -Show starts nothing. -Fps: without the timing, for fps.
param([string]$Folder = 'wide-nospill-peng', [int]$Starts = 4, [switch]$Fps, [switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; if (-not (Test-Path "$v\bin\direct\$Folder")) { throw $Folder }
$all = ((& "$w\long-fly.ps1" -Name v9h -Show) -join ' ').Trim() + $(if ($Fps) { '' } else { ' LARP_PC_RENDER_TIMES=1 LARP_PC_RENDER_TIMES_NAMED=400' })
$sets = "ours:$all", "peng:$all LARP_PC_RENDER_SWAP=$v\bin\direct\$Folder"
if ($Show) { $sets; return }
& "$l\loop.ps1" ab @sets -Starts $Starts -Track lap-day *> "$w\peng$(if ($Fps) { '-fps' }).out"
