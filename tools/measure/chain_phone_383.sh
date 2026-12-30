#!/bin/sh
# R383: bad env + texture-order fix; the capture is asked by itself at the
# phone shot (light log: 20-40 candidates past frame 2800), three times 40
# frames apart, 3 frames each, so no one has to watch.
S=@WORK@/victory-cache/scripts
L=@WORK@/victory-cache/logs
n=383
C=$L/run${n}_capture
while tasklist | grep -qi victory.exe; do sleep 5; done
powershell -NoProfile -ExecutionPolicy Bypass -File "$S/launch_r$n.ps1" > "$L/chain_r$n.txt" 2>&1 &
lp=$!
sleep 60
asked=0; last=0; t=0
while :; do
  line=$(grep -aoE 'lights frame [0-9]+ source [0-9]+ candidates [0-9]+' "$L/run$n.err" 2>/dev/null | tail -1)
  f=$(echo "$line" | awk '{print $3}'); c=$(echo "$line" | awk '{print $7}')
  if [ -n "$f" ] && [ "$f" -gt 2800 ] && [ "$c" -ge 20 ] && [ "$c" -le 40 ] && [ $asked -lt 3 ] && [ $((f - last)) -ge 40 ]; then
    mkdir -p "$C"; echo 3 > "$C/dump"; asked=$((asked+1)); last=$f; echo "R$n asked capture $asked at frame $f ($c candidates)"
  fi
  if [ -n "$f" ] && [ "$f" -gt 3300 ]; then echo "R$n reached frame $f"; break; fi
  if ! tasklist | grep -qi victory.exe; then echo "R$n victory exited at frame ${f:-none}"; break; fi
  t=$((t+5)); if [ $t -gt 2400 ]; then echo "R$n timeout at frame ${f:-none}"; break; fi
  sleep 5
done
taskkill //F //IM victory.exe > /dev/null 2>&1
kill $lp 2>/dev/null
echo "capture files: $(ls $C 2>/dev/null | wc -l)"
echo "chain done"
