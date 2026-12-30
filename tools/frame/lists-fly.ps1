# 12/29: when each list was begun, closed, handed in, and ran (L lines), and each frame's marks; standing flight over three places
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="exe=$w\build19\vodka.exe LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RUNS_FILE=@WORK@\victory-cache\joinps\pack\render.runs LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill LARP_PC_ASLEEP=2 LARP_PC_RENDER_EVERY=100 LARP_PC_RENDER_TIMES_NAMED=900 LARP_PC_RENDER_LISTS=1 LARP_PC_RENDER_TIMES_FILE=$w\lists.txt"
& "$l\loop.ps1" ab "a:$s" "b:$s" -Starts 0 -Track pics3 *> "$w\lists-fly.out"
