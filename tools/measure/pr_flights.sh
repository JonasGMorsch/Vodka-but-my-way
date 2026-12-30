#!/bin/bash
# 12/28: the flights the big PR still needs, one after the other: pictures of the new pack and of v7k on the same route and moments, then nine laps
S=@WORK@/victory-cache/scripts; L=@WORK@/GTA6/PrivateBuildV8/cache/loop-fly/flights.txt; say() { echo "$(date +%T) $*" >> $L; }; : > $L
free() { while tasklist | grep -qiE "larp-134|virage.exe"; do sleep 3; done; sleep ${1:-10}; }
free 20; say new pack pictures; bash $S/dive_ab.sh v8pn pr-new fast-drive-short-day 40 28 >> $L 2>&1
free 30; say v7k pictures; bash $S/dive_ab.sh v8pd pr-old fast-drive-short-day 40 28 >> $L 2>&1
free 30; say laps; (cd $S && py -3.11 laps.py prlaps v8pn,v8pd,v8pd,v8pn,v8pn,v8pd,v8td,v8td,v8td "for the big PR: the pack made anew (v8pn) against v7k (v8pd), both v8d direct, and the older renderer of the same build v8d (v8td); 4K by day" --now --day) >> $L 2>&1
say ALL-DONE
