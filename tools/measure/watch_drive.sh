# Waits for a drive by its game process, not by a time (12/26). One line per thing that happens; ends with the batch.
# usage: watch_drive.sh <output file of the batch> <text that ends it>
B=@WORK@/GTA6/PrivateBuildV6/benchmarks; was=0; told=; n0=$(ls -t $B | head -1); quiet=0
while :; do
  if tasklist //FI "IMAGENAME eq larp-134-v6.exe" //NH 2>/dev/null | grep -q larp-134; then
    [ $was = 0 ] && { was=1; echo "game started $(date +%T)"; }
    r=$(ls -t $B | head -1); if [ "$r" != "$n0" ] && [ "$told" != "$r" ]; then
      e=$(grep -aE "device removed|panicked at|crash report|unhandled exception|first-chance exception 0x8000000[34]" "$B/$r/victory.log" 2>/dev/null | head -1 | cut -c1-260)
      [ -n "$e" ] && { told=$r; echo "FAILED in $r: $e"; exit 2; }
    fi
  elif [ $was = 1 ]; then
    was=0; r=$(ls -t $B | head -1); e=$(grep -acE "device removed|panicked at|first-chance exception 0x8000000[34]" "$B/$r/victory.log" 2>/dev/null)
    [ "$3" = pack ] || end=1
    echo "game ended $(date +%T), run $r, failure lines: $e"; n0=; [ -n "$end" ] && exit 0
  fi
  grep -qE "$2|not driven|Traceback" "$1" 2>/dev/null && { echo "batch done $(date +%T)"; exit 0; }
  sleep 2
done
