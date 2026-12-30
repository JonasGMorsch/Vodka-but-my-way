#!/bin/bash
# 12/27: the tester pack from its own folder, with nothing prepared. Waits until no game and no pack maker runs. usage: pack_test.sh prepare | drives
N=@WORK@/to-team/vodka-v7-rdna3-20261227; cd @WORK@/to-team/vodka-v7-rdna3-20261227 || exit 1
PS="powershell -NoProfile -ExecutionPolicy Bypass"
n=0; while [ $n -lt 6 ]; do if tasklist | grep -qi "larp-134\|make-pack"; then n=0; else n=$((n+1)); fi; sleep 10; done; echo "$(date +%T) begins"
case $1 in
 prepare) $PS -File $N/prepare.ps1; echo "exit $?"; for i in 2 3; do echo "--- $i"; grep -v "not taken\|RT-HOST" logs/prepare-$i.log | tail -9 | cut -c1-200; done; ls -la pack | awk '{print $5,$9}'; grep -a -c " ERROR " logs/prepare-4-render.log; tail -3 logs/prepare-4-render.log | cut -c1-220; du -sh cache | cut -f1 ;;
 drives) cd bin; $PS -File $N/bin/ab_interleave.ps1 -Order base -Track fast-drive-short -Tag first; py -3 -I improve.py --read first; py -3 -I laps.py lap1 "sorted:LARP_PC_SORT=64" "apart:LARP_PC_SORT=0" --laps 3 ;;
esac
echo "$(date +%T) ends"
