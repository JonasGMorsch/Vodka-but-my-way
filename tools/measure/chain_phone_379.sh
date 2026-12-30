#!/bin/sh
# R379 (bad env + VICTORY_LIGHT_WATCH): self-driving, stops past frame 3200.
S=@WORK@/victory-cache/scripts
L=@WORK@/victory-cache/logs
n=379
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
grep -a "light watch" "$L/run$n.err" | grep -av " hit " | head -5
echo "hits logged: $(grep -ac 'light watch hit' "$L/run$n.err")"
echo "chain done"
