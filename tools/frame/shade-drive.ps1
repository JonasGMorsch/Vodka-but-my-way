# 12/29: driving laps, shadow maps beside the lighting against as it was; FSR beside the next frame in both
param([string]$Build = 'build23', [int]$Starts = 6, [string]$Track = 'lap-day')
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="exe=$w\$Build\vodka.exe LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RUNS_FILE=@WORK@\victory-cache\joinps\pack\render.runs LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill LARP_PC_ASLEEP=2 LARP_PC_UPSCALE_BESIDE=1"
& "$l\loop.ps1" ab "off:$s" "shade:$s LARP_PC_SHADOWS_BESIDE=1" -Starts $Starts -Track $Track *> "$w\shade-drive.out"
