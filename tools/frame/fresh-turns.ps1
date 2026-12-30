# 12/29: first uses that wait for nothing (LARP_PC_FRESH: a bit for each of the engine's states; 32 = written by shaders), by turns; the counts of all states go to the log
param([int[]]$Values = @(0,32), [string]$Build = 'build20', [string]$Track = 'stand3s')
& "$PSScriptRoot\live-turns.ps1" -Switch LARP_PC_FRESH -Values $Values -Build $Build -Seconds 6 -Track $Track -More "LARP_PC_ASLEEP=2 LARP_PC_FRESH_COUNT=1 LARP_PC_RUNS_FILE=@WORK@\victory-cache\joinps\pack\render.runs" -Shots
