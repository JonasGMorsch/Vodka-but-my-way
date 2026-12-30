#!/bin/bash
cd @WORK@/victory-cache/scripts; powershell -NoProfile -ExecutionPolicy Bypass -File who_is_here.ps1 2>&1 | tail -1
py -3.11 session.py q59 dq4c "4K: the quick build of the full build's source (q58 again, whose start lost the card)" "quick:LARP_FG_PATCHES=0" --laps 4 --now > ../logs/session-q59.log 2>&1; tail -1 ../logs/session-q59.log | cut -c1-200
L=$(ls -td ../../GTA6/PrivateBuildV6/benchmarks/202612* | head -1)/victory.log; sed 's/\x1b\[[0-9;]*m//g' $L > ../logs/victory-q59.txt; echo "errors $(grep -a -c ' ERROR \|panicked' ../logs/victory-q59.txt)"; grep -A8 "session q59" ../../runners/RUN_LOG.md | grep "^| [1-4] " | cut -c1-90; sha256sum ../../GTA6/PrivateBuildV6/bin/larp-134-v6.exe | cut -c1-8
