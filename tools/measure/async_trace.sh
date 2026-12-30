#!/bin/bash
# 12/27: one start with the title's own async compute, traced: who holds the line? usage: async_trace.sh <tag> <setting> [laps=2]
cd @WORK@/victory-cache/scripts; powershell -NoProfile -ExecutionPolicy Bypass -File who_is_here.ps1 2>&1 | tail -1
rm -f ../logs/frames-now.txt ../logs/passes-now.txt
py -3.11 session.py $1 $2 "4K: the title's own async compute, traced: which task holds the line" "async:LARP_FG_PATCHES=0" --laps ${3:-2} --trace --now > ../logs/session-$1.log 2>&1; tail -4 ../logs/session-$1.log | cut -c1-220
L=$(ls -td ../../GTA6/PrivateBuildV6/benchmarks/202612* | head -1)/victory.log; sed 's/\x1b\[[0-9;]*m//g' $L > ../logs/victory-$1.txt
echo "errors $(grep -a -c ' ERROR \|panicked' ../logs/victory-$1.txt)"; grep -a "vodka::lent" ../logs/victory-$1.txt | tail -1 | cut -c12-260
mkdir -p ../logs/$1; cp -p ../logs/frames-now.txt ../logs/passes-now.txt ../logs/$1/ 2>/dev/null; ls -la ../logs/$1; ls -la ../xperf/$1* 2>/dev/null
tasklist | grep -i larp-134; sha256sum ../../GTA6/PrivateBuildV6/bin/larp-134-v6.exe | cut -c1-8
