#!/bin/bash
# 12/28: after the laps: the new pack's pictures again, now that its shaders are ready
S=@WORK@/victory-cache/scripts; F=@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/flights.txt; until grep -q ALL-DONE $F; do sleep 3; done; sleep 20
echo "$(date +%T) new pack pictures again" >> $F; bash $S/dive_ab.sh v8pn pr-new2 fast-drive-short-day 40 30 >> $F 2>&1; echo "$(date +%T) DONE-2" >> $F
