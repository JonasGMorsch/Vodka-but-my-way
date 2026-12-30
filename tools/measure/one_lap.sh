#!/bin/bash
# One 4K lap with pictures, then what matters of its log (12/27). usage: one_lap.sh <tag> <row> "<why>" [laps] [live switches: A=1,B=2]
cd @WORK@/victory-cache/scripts; T=$1; N=${4:-1}
powershell -NoProfile -ExecutionPolicy Bypass -File who_is_here.ps1 2>&1 | tail -1
(powershell -NoProfile -ExecutionPolicy Bypass -File drive_shots.ps1 -Out @WORK@/victory-cache/shots/$T -Every 5 -Skip 45 -Max 9 > ../logs/shots-$T.log 2>&1 &)
timeout $((200+80*N)) py -3.11 session.py $T $2 "$3" "$2:${5:-LARP_PC_RAYS_AHEAD=1}" --laps $N --now > ../logs/session-$T.log 2>&1; tail -1 ../logs/session-$T.log | cut -c1-220
L=$(ls -td ../../GTA6/PrivateBuildV6/benchmarks/202612* | head -1)/victory.log; sed 's/\x1b\[[0-9;]*m//g' $L > ../logs/victory-$T.txt
grep -a "vodka::lent\|unhandled\|panick\|device removed\|async compute" ../logs/victory-$T.txt | cut -c12-210 | head -40
grep -a -A14 "unhandled exception" ../logs/victory-$T.txt | grep "#" | head -8; tail -1 ../logs/victory-$T.txt | cut -c1-200
cp ../logs/passes-now.txt ../logs/passes-$T.txt; cp ../logs/frames-now.txt ../logs/frames-$T.txt; tasklist | grep -i larp-134; sha256sum ../../GTA6/PrivateBuildV6/bin/larp-134-v6.exe | cut -c1-8
