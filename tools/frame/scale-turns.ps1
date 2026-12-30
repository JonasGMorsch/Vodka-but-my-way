# 12/29: FSR on its own queue beside the next frame's first draws (LARP_PC_UPSCALE_BESIDE), by turns
param([string]$Build = 'build21', [string]$Track = 'stand3s')
& "$PSScriptRoot\live-turns.ps1" -Switch LARP_PC_UPSCALE_BESIDE -Values @(0,1) -Build $Build -Seconds 6 -Track $Track -More "LARP_PC_ASLEEP=2 LARP_PC_RUNS_FILE=@WORK@\victory-cache\joinps\pack\render.runs" -Shots
