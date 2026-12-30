#!/bin/bash
# 12/27: build, then one start: pictures in the lap that is not counted, then three settings by turns
cd @WORK@/victory-cache; bash scripts/put_v7k.sh > logs/put-dq39.log 2>&1 || { tail -5 logs/put-dq39.log; exit 1; }; tail -3 logs/put-dq39.log; cd scripts
powershell -NoProfile -ExecutionPolicy Bypass -File who_is_here.ps1 2>&1 | tail -1
(powershell -NoProfile -ExecutionPolicy Bypass -File drive_shots.ps1 -Out @WORK@/victory-cache/shots/q55 -Every 5 -Skip 45 -Max 8 > ../logs/shots-q55.log 2>&1 &)
py -3.11 session.py q55 dq4f "4K: one whole picture for frame generation and the panel alone twice (patches) against two whole ones (two)" "patches:LARP_FG_PATCHES=1" "two:LARP_FG_PATCHES=0" --laps 7 --now > ../logs/session-q55.log 2>&1; tail -4 ../logs/session-q55.log | cut -c1-260
L=$(ls -td ../../GTA6/PrivateBuildV6/benchmarks/202612* | head -1)/victory.log; sed 's/\x1b\[[0-9;]*m//g' $L > ../logs/victory-q55.txt; cp ../logs/passes-now.txt ../logs/passes-q55.txt; cp ../logs/frames-now.txt ../logs/frames-q55.txt
grep -a -o "screen: .\{0,220\}" ../logs/victory-q55.txt | tail -1; py -3.11 pause_where.py ../logs/frames-q55.txt | head -6 | cut -c1-260; tasklist | grep -i larp-134; sha256sum ../../GTA6/PrivateBuildV6/bin/larp-134-v6.exe | cut -c1-8
