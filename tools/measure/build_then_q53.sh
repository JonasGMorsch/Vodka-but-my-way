#!/bin/bash
# 12/27: build, then one start: pictures in the lap that is not counted, then three settings by turns
cd @WORK@/victory-cache; bash scripts/put_v7k.sh > logs/put-dq37.log 2>&1 || { tail -5 logs/put-dq37.log; exit 1; }; tail -3 logs/put-dq37.log; cd scripts
powershell -NoProfile -ExecutionPolicy Bypass -File who_is_here.ps1 2>&1 | tail -1
(powershell -NoProfile -ExecutionPolicy Bypass -File drive_shots.ps1 -Out @WORK@/victory-cache/shots/q53 -Every 5 -Skip 45 -Max 8 > ../logs/shots-q53.log 2>&1 &)
py -3.11 session.py q53 dq4f "4K: sorted draws with their own stencil value, 64 or 32 held back, against as they come" "s64:LARP_PC_SORT=64" "s32:LARP_PC_SORT=32" "asis:LARP_PC_SORT=0" --laps 7 --now > ../logs/session-q53.log 2>&1; tail -4 ../logs/session-q53.log | cut -c1-260
L=$(ls -td ../../GTA6/PrivateBuildV6/benchmarks/202612* | head -1)/victory.log; sed 's/\x1b\[[0-9;]*m//g' $L > ../logs/victory-q53.txt; cp ../logs/passes-now.txt ../logs/passes-q53.txt; cp ../logs/frames-now.txt ../logs/frames-q53.txt
py -3.11 run_ends.py ../logs/victory-q53.txt LARP_PC_SORT; tasklist | grep -i larp-134; sha256sum ../../GTA6/PrivateBuildV6/bin/larp-134-v6.exe | cut -c1-8
