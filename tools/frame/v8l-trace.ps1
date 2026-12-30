$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="exe=$w\full-v8l\vodka.exe LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RUNS_FILE=$t\base-pack\render.runs LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill"
& "$l\loop.ps1" trace "v8l:$s" -Track lap-day -Seconds 15 *> "$w\v8l-trace.out"
