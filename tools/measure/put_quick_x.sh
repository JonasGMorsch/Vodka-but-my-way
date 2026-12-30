# 12/26: the quick build goes to its fixed name, its symbols are kept, its pipelines prepared. usage: bash put_quick_x.sh [pack=v7k]
S=@WORK@/victory-cache/scripts; Q=@WORK@/runners/vodka077v5/target-dev-build/release; B=@WORK@/GTA6/PrivateBuildV6/bin
cp $Q/vodka.exe $B/larp-134-v7dq.exe; H=$(sha256sum $B/larp-134-v7dq.exe | cut -c1-8); D=$S/../xperf/pdb-v7dq-$H; mkdir -p $D; cp $Q/vodka.exe $Q/vodka.pdb $D/; echo "quick build $H"
cd $S; py -3.11 guard.py 2400 powershell -NoProfile -ExecutionPolicy Bypass -File @WORK@/GTA6/PrivateBuildV6/bin/direct_prepare.ps1 -Exe larp-134-v7dq.exe -Pack "v7\\${1:-v7k}.pack" -Threads 34 2>&1 | tail -4 | cut -c1-300
