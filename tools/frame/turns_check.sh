# standing flight by turns, then its times and pictures. usage: turns_check.sh <build>
cd @WORK@/GTA6/PrivateBuildV8/cache/loop-fly; date; powershell -NoProfile -ExecutionPolicy Bypass -File shade-turns.ps1 -Build $1; date
D=$(ls -td work/runs/*/ | head -1); echo $D; grep -c " ERROR " $D/victory.log; grep -oE "lighting beside, with shadow maps[^;]*" $D/victory.log | tail -1
py -3.11 @WORK@/victory-cache/scripts/turns_read.py ${D%/} live-LARP_PC_SHADOWS_BESIDE.log 2>&1 | head -4 | cut -c1-240
ls pics-live | wc -l; py -3.11 -W ignore shots_pair.py live-LARP_PC_SHADOWS_BESIDE.log shade-pair.png 2>&1 | tail -4; ls -la shade-pair*
