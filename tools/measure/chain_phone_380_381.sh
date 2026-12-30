#!/bin/sh
# R380 (bad env) then R381 (good env), both with VICTORY_LIGHT_WATCH (follows
# the light's switch-off writer to its controller's on/off byte). Self-driving.
S=@WORK@/victory-cache/scripts
L=@WORK@/victory-cache/logs
for n in 380 381; do
  while tasklist | grep -qi victory.exe; do sleep 5; done
  powershell -NoProfile -ExecutionPolicy Bypass -File "$S/launch_r$n.ps1" > "$L/chain_r$n.txt" 2>&1 &
  lp=$!
  sleep 60
  t=0
  while :; do
    f=$(grep -aoE 'lights frame [0-9]+' "$L/run$n.err" 2>/dev/null | tail -1 | grep -oE '[0-9]+$')
    if [ -n "$f" ] && [ "$f" -gt 3200 ]; then echo "R$n reached frame $f"; break; fi
    if ! tasklist | grep -qi victory.exe; then echo "R$n victory exited at frame ${f:-none}"; break; fi
    t=$((t+20)); if [ $t -gt 2400 ]; then echo "R$n timeout at frame ${f:-none}"; break; fi
    sleep 20
  done
  taskkill //F //IM victory.exe > /dev/null 2>&1
  kill $lp 2>/dev/null
  echo "R$n switch hits: $(grep -ac 'SWITCH controller' "$L/run$n.err")"
  sleep 10
done
echo "chain done"
