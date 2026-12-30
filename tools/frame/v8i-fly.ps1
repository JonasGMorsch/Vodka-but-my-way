$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'
& "$l\loop.ps1" ab "i:" "g:exe=@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\build3\vodka.exe LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-tiles" -Starts 4 -Track scenes *> "$w\v8i-scenes.out"
& "$l\loop.ps1" ab "i:" "g:exe=@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\build3\vodka.exe LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-tiles" -Starts 4 *> "$w\v8i-lap.out"
