# 12/29: driving laps, joined draws with the usual pixel programs (before) against those with their rows (rows); reflections' empty programs left out in both
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="exe=$w\build19\vodka.exe LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill LARP_PC_RENDER_EVERY=300 LARP_PC_ASLEEP=2"
& "$l\loop.ps1" ab "before:$s LARP_PC_RUNS_FILE=$t\base-pack\render.runs" "rows:$s LARP_PC_RUNS_FILE=@WORK@\victory-cache\joinps\pack\render.runs" -Starts 6 -Track lap-day *> "$w\pixels-drive.out"
