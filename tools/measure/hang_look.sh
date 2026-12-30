#!/bin/bash
# 12/27: one lap; as soon as its log says <word> and then no line for 5 s, every thread's stack goes to logs/hang-<tag>.txt (cdb, not invasive). usage: hang_look.sh <tag> <row> "<word>"
cd @WORK@/victory-cache/scripts; T=$1; BD=../../GTA6/PrivateBuildV6/benchmarks; OLD=$(ls -td $BD/202612* | head -1)
(timeout 260 py -3.11 session.py $T $2 "why it stands still" "$2:LARP_PC_RAYS_AHEAD=1" --laps 1 --now > ../logs/session-$T.log 2>&1 &)
for i in $(seq 1 170); do sleep 0.5; R=$(ls -td $BD/202612* | head -1); [ "$R" = "$OLD" ] && continue; grep -aq "$3" $R/victory.log 2>/dev/null || continue
  N=$(($(date +%s)-$(stat -c %Y $R/victory.log))); [ $N -ge 4 ] || continue
  P=$(tasklist //FI "IMAGENAME eq larp-134-v6.exe" //FO CSV //NH | head -1 | cut -d'"' -f4); echo "stands still for $N s, process $P"
  export _NT_SYMBOL_PATH="$(cygpath -w $(ls -d ../xperf/pdb-v7dq-* -t | head -1))"
  timeout 60 "/c/Program Files (x86)/Windows Kits/10/Debuggers/x64/cdb.exe" -pv -p $P -c ".lines -d; lm m larp*; ~*k 26; !locks; qd" > ../logs/hang-$T.txt 2>&1; break; done
sed 's/\x1b\[[0-9;]*m//g' $R/victory.log > ../logs/victory-$T.txt; wc -l ../logs/hang-$T.txt; sleep 25; tasklist | grep -i larp-134
