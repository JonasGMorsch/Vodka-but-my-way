# 12/29: draws joined whatever the pixel program's values are (1) against runs that end where those change (0), by turns
& "$PSScriptRoot\live-turns.ps1" -Switch LARP_PC_RUNS_PIXELS -Values @(0,1) -Build build19 -Seconds 6 -More "LARP_PC_ASLEEP=2 LARP_PC_RUNS_FILE=@WORK@\victory-cache\joinps\pack\render.runs" -Shots
