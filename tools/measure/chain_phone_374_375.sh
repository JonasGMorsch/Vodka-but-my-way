#!/bin/sh
# R374 (phone black) then R375 (phone works), each with a memory snapshot at the phone shot: each runs until its light log
# passes frame 3150 (the cafe phone shot is ~2650-2800), then is stopped.
# Self-driving (VICTORY_KEYS f400:Enter), no user dumps.
S=@WORK@/victory-cache/scripts
L=@WORK@/victory-cache/logs
for n in 374 375; do
  while tasklist | grep -qi victory.exe; do sleep 5; done
  powershell -NoProfile -ExecutionPolicy Bypass -File "$S/launch_r$n.ps1" > "$L/chain_r$n.txt" 2>&1 &
  lp=$!
  sleep 60
  t=0
  while :; do
    f=$(grep -aoE 'lights frame [0-9]+' "$L/run$n.err" 2>/dev/null | tail -1 | grep -oE '[0-9]+$')
    if grep -aq "memory dump frame" "$L/run$n.err" 2>/dev/null; then echo "R$n snapshot: $(grep -a "memory dump frame" "$L/run$n.err" | sed "s/.*memory dump/memory dump/")"; break; fi; if [ -n "$f" ] && [ "$f" -gt 3400 ]; then echo "R$n no snapshot by frame $f"; break; fi
    if ! tasklist | grep -qi victory.exe; then echo "R$n victory exited at frame ${f:-none}"; break; fi
    t=$((t+20)); if [ $t -gt 1800 ]; then echo "R$n timeout at frame ${f:-none}"; break; fi
    sleep 20
  done
  taskkill //F //IM victory.exe > /dev/null 2>&1
  kill $lp 2>/dev/null
  sleep 10
done
echo "chain done"
