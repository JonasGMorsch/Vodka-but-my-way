# look.sh <row> <tag> <sheet folder name> [seconds until the picture]: one flight over the spot, one listed frame, the game's log beside it
S=@WORK@/victory-cache/shots-hunt/$3; mkdir -p "$S"
cd @WORK@/GTA6/PrivateBuildV6/bin
(powershell -NoProfile -ExecutionPolicy Bypass -File ab_interleave.ps1 -Order $1 -Track ${5:-dive-spot} -Tag $2 2>&1 | tail -2 | cut -c1-120) &
until tasklist | grep -qi larp-134-v6; do sleep 0.5; done; sleep ${4:-57}; touch $S/sheet.ask
powershell -NoProfile -ExecutionPolicy Bypass -File @WORK@/victory-cache/scripts/hunt_shot.ps1 -Out @WORK@/victory-cache/shots-hunt/$3/shot.jpg; wait
R=$(ls -td @WORK@/GTA6/PrivateBuildV6/benchmarks/*/ | head -1); cp $R/victory.log $S/victory.log; echo "log: $R"; grep -ac "COPY frame" $S/victory.log
