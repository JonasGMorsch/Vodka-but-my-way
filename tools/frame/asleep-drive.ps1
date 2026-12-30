$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="exe=$w\build15\vodka.exe LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RUNS_FILE=$t\base-pack\render.runs LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill LARP_PC_RENDER_EVERY=300"
& "$l\loop.ps1" ab "send:$s LARP_PC_ASLEEP=0" "skip:$s LARP_PC_ASLEEP=2" -Starts 6 -Track lap-day *> "$w\asleep-drive.out"
