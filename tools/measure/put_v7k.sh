# 12/27: build the quick build of vodka092, keep its symbols, put it to its fixed name, prepare its pipelines. usage: bash put_v7k.sh
S=@WORK@/victory-cache/scripts; Q=@WORK@/runners/vodka077v5/target-dev-build/release; B=@WORK@/GTA6/PrivateBuildV6/bin
bash $S/dev.sh build 2>&1 | tail -2; [ "${PIPESTATUS[0]}" = 0 ] || exit 1
cp $Q/vodka.exe $B/larp-134-v7dq.exe; H=$(sha256sum $B/larp-134-v7dq.exe | cut -c1-8); D=$S/../xperf/pdb-v7dq-$H; mkdir -p $D; cp $Q/vodka.exe $Q/vodka.pdb $D/; echo "quick build $H"
cd $S; py -3.11 guard.py 700 powershell -NoProfile -ExecutionPolicy Bypass -File @WORK@/GTA6/PrivateBuildV6/bin/direct_prepare.ps1 -Exe larp-134-v7dq.exe -Pack 'v7\v7k.pack' -Threads 34 2>&1 | tail -3 | cut -c1-160
