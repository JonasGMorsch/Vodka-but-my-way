#!/bin/bash
# dive_ab.sh <row> <name> [track] [skip] [max]: one run of a camera route with pictures every 2 s, and a sheet of them (12/27)
O=@WORK@/victory-cache/shots-hunt/$2; mkdir -p $O; cd @WORK@/GTA6/PrivateBuildV6/bin
powershell -NoProfile -ExecutionPolicy Bypass -File @WORK@/victory-cache/scripts/drive_shots.ps1 -Out $O -Skip ${4:-50} -Every 2 -Max ${5:-40} > /dev/null 2>&1 &
powershell -NoProfile -ExecutionPolicy Bypass -File ab_interleave.ps1 -Order $1 -Track ${3:-dive-spot} -Tag $2 2>&1 | tail -2 | cut -c1-160
wait; py -3.11 -I @HOME@/AppData/Local/Temp/claude/s/282039975234/scratchpad/sheet.py $O @HOME@/AppData/Local/Temp/claude/s/282039975234/scratchpad/$2.jpg 6
