# 12/26: one lap with a trace of the camera's first movement (from ~3 s before the flight, 8 s). usage: bash lap_start_trace.sh <setting> <tag>; then unpacked, .etl deleted
S=@WORK@/victory-cache/scripts; N=$2-1-$1; X=@WORK@/victory-cache/xperf
cd $S
powershell -NoProfile -Command "Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','@WORK@\GTA6\PrivateBuildV6\bin\trace_at_flight.ps1','-Label','$N','-Warm','-Delay','7','-Seconds','9'"
py -3.11 guard.py 300 powershell -NoProfile -ExecutionPolicy Bypass -File "@WORK@/GTA6/PrivateBuildV6/bin/ab_interleave.ps1" -Order $1 -Tag $2 -Track fast-drive-short 2>&1 | tail -15 | cut -c1-300
for i in $(seq 60); do grep -q "^done" $X/$N.txt 2>/dev/null && break; sleep 1; done
H=$(sha256sum @WORK@/GTA6/PrivateBuildV6/bin/larp-134-v7dq.exe | cut -c1-8)
export _NT_SYMBOL_PATH="$(cygpath -w $(ls -d $S/../xperf/pdb-v7dq-* | grep -i $H));C:\\symbols" _NT_SYMCACHE_PATH='C:\symcache'
py -3.11 dxg_dump.py $X/$N.etl $X/$N-dxg.gz & py -3.11 trace_pack_fast.py $X/$N.etl larp-134-v6.exe $X/$N.pkl & wait
[ -s $X/$N.pkl ] && [ -s $X/$N-dxg.gz ] && rm -f $X/$N.etl $X/$N-kernel.etl $X/$N-gpu.etl
ls -la $X/$N*
