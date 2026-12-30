$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RUNS_FILE=$t\base-pack\render.runs LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill"
& "$l\loop.ps1" ab "v8j:exe=$w\full-v8j\vodka.exe $s" "v8k:exe=$w\full-v8k\vodka.exe $s" -Starts 6 *> "$w\full-laps.out"
