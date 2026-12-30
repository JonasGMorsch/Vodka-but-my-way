$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $x="exe=$w\build9\vodka.exe LARP_PC_FORMS=@WORK@\victory-cache\forms\bench LARP_PC_RENDER_EVERY=60 LARP_PC_RENDER_TIMES_NAMED=900 LARP_IN_WORLD_PIPELINE_WORKERS=32"
& "$l\loop.ps1" ab "forms:$x" "again:$x LARP_HITCH_MS=33" -Starts 1 -Track stand3 *> "$w\forms.out"
