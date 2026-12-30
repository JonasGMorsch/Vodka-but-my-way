# One idea, start to finish, each step guarded: build + tests together, install, one drive, reports. Stops at the first thing wrong.
# usage: try.sh <setting> <tag> [track]    normal: 100 s + the drive (short 95 s, long 225 s, plus ~15 s start)
S=@WORK@/victory-cache/scripts; G="py -3.11 $S/guard.py"; T=${3:-fast-drive-short}; N=115; [ $T = fast-drive ] && N=245
$G 75 bash $S/dev.sh build > /tmp/try-build.txt & $G 95 bash $S/dev.sh test > /tmp/try-test.txt; t=$?; wait $!; b=$?
grep -vE "\.\.\. ok|^--|^$" /tmp/try-build.txt | tail -8; grep -E "test result: .*[1-9][0-9]{3} passed|FAILED|panicked|^error|exit|STOPPED" /tmp/try-test.txt | tail -12
[ $t = 0 ] && [ $b = 0 ] || { echo "no drive: build $b, tests $t"; exit 1; }
cmp -s @WORK@/runners/vodka077v5/target-dev-build/release/vodka.exe @WORK@/GTA6/PrivateBuildV6/bin/larp-134-v7me.exe && [ -z "$SAME" ] && { echo "no drive: the exe is the one driven before (SAME=1 to drive it again)"; exit 1; }
powershell -NoProfile -ExecutionPolicy Bypass -File "$S/dev_drive.ps1" -Exe larp-134-v7me.exe -Tag none
$G $N bash $S/drive.sh $1 $2 $T || exit 2
cd @WORK@; R=$(ls -td GTA6/PrivateBuildV6/benchmarks/*/ | head -1); py -3.11 $S/mip_frames.py $R 12; py -3.11 $S/slow_frames.py "^$2-[0-9]+-$1" 40 | cut -c1-300 | head -${4:-42}
