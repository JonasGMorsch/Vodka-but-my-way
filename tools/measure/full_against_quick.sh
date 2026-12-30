#!/bin/bash
# 12/27: full build v7dp against the quick build of the same source, 4K, one start each, the first lap of each not to be counted
cd @WORK@/victory-cache/scripts; powershell -NoProfile -ExecutionPolicy Bypass -File who_is_here.ps1 2>&1 | tail -1
for x in "q57 dp4c full" "q58 dq4c quick"; do set -- $x; py -3.11 session.py $1 $2 "4K: the full build (fat LTO, one unit, no PGO) against the quick one of the same source: $3" "$3:LARP_FG_PATCHES=0" --laps 4 --now > ../logs/session-$1.log 2>&1; tail -2 ../logs/session-$1.log | cut -c1-200; L=$(ls -td ../../GTA6/PrivateBuildV6/benchmarks/202612* | head -1)/victory.log; sed 's/\x1b\[[0-9;]*m//g' $L > ../logs/victory-$1.txt; date +%T; done
grep -A8 "session q5[78]" ../../runners/RUN_LOG.md | grep "^| [1-4] " | cut -c1-90
for q in q57 q58; do echo "$q errors: $(grep -a -c ' ERROR \|panicked\|unhandled exception' ../logs/victory-$q.txt)"; done
tasklist | grep -i larp-134; sha256sum ../../GTA6/PrivateBuildV6/bin/larp-134-v6.exe | cut -c1-8
