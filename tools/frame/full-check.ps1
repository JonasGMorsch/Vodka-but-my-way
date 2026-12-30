param([string]$Track)
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="exe=$w\full-v8k\vodka.exe LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RUNS_FILE=$t\base-pack\render.runs LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill LARP_PC_KNOWN_CHECK=1"
& "$l\loop.ps1" ab "a:$s" "b:$s" -Starts 0 -Track $Track *> "$w\full-check-$Track.out"
