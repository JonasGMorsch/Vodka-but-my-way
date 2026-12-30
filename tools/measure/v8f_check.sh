#!/bin/bash
# v8f_check.sh: everything that waits for a free PC on 12/28, in one go, about 35 minutes. Start it only when the owner has said the PC is free.
# 1 first start of v8f (compiles about 4,700 more pipelines once), over the sea; 2 the wall with the crane's shadow; 3 laps v8f against v8d, the older renderer of v8f; 4 one traced drive at a small picture for the processor's waits.
S=@WORK@/victory-cache/scripts; W=@HOME@/AppData/Local/Temp/claude/s/282039975234/scratchpad; L=$W/v8f_check.txt; B=@WORK@/GTA6/PrivateBuildV6/benchmarks; : > $L; say() { echo "$(date +%T) $*" | tee -a $L; }
ok() { d=$(ls -td $B/*/ | head -1); f=$d/victory.log; say "$1: $(basename $d) panics $(grep -ac panicked $f), removed $(grep -acE '0x887A000[567]' $f), $(grep -aoE "frames' data: [0-9]+ MiB of the card's" $f | tail -1), $(grep -aoE '[0-9]+ of them in no list so far' $f | tail -1)"; ! grep -aqE '0x887A000[567]|panicked' $f; }
. $S/disk_guard.sh 30
say "1 sea"; bash $S/dive_ab.sh v8pe v8f-sea dive-spot 50 14 >> $L 2>&1; ok sea || { say "STOP: the first start failed"; exit 1; }
sleep 30; say "2 wall"; TRACK=crane-rush SKIP=58 EACH=4 bash $W/wall.sh v8pe v8f-wall a b c d >> $L 2>&1; ok wall || { say "STOP: the wall failed"; exit 1; }
sleep 30; say "3 laps"; (cd $S && py -3.11 laps.py v8f1 v8pd,v8pe,v8pe,v8pd,v8pd,v8pe,v8te,v8te,v8te "full build v8f against v8d as played (4K, by day), and the older renderer of v8f for the official comparison" --now --day) >> $L 2>&1
sleep 30; say "4 trace"; powershell -NoProfile -ExecutionPolicy Bypass -File $S/trace_drives.ps1 -Order v8p4 -Tag v8p4 -Pdb '@WORK@\GTA6\PrivateBuildV8\bin' >> $L 2>&1
say ALL-DONE
