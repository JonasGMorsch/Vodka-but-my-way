# 12/29: driving laps, FSR on its own queue beside the next frame's first draws against as it was
param([string]$Build = 'build22', [int]$Starts = 6)
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="exe=$w\$Build\vodka.exe LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RUNS_FILE=@WORK@\victory-cache\joinps\pack\render.runs LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill LARP_PC_ASLEEP=2"
& "$l\loop.ps1" ab "off:$s" "over:$s LARP_PC_UPSCALE_BESIDE=1" -Starts $Starts -Track lap-day *> "$w\scale-drive.out"
