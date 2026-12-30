# 12/29: shadow maps beside the lighting (LARP_PC_SHADOWS_BESIDE), by turns, standing; FSR beside the next frame in both
param([string]$Build = 'build23', [string]$Track = 'stand3s')
& "$PSScriptRoot\live-turns.ps1" -Switch LARP_PC_SHADOWS_BESIDE -Values @(0,1) -Build $Build -Seconds 6 -Track $Track -More "LARP_PC_ASLEEP=2 LARP_PC_UPSCALE_BESIDE=1 LARP_PC_RUNS_FILE=@WORK@\victory-cache\joinps\pack\render.runs" -Shots
