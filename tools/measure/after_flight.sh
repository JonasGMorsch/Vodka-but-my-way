# what a start of the loop left (12/30): bash after_flight.sh <out file> [runs folder]
W=@WORK@/GTA6/PrivateBuildV8/cache/loop-fly; R=${2:-$W/work/runs}; r=$R/$(ls -t $R | head -1); f=$r/victory.log
tr -d '\000' < $1 | grep -E "fps,|once more|WARN|Stopped|no lap" | cut -c1-200; echo "$(basename $r): errors $(grep -c ' ERROR ' $f), lost card $(grep -ciE 'device removed|0x887A' $f), panics $(grep -c 'panicked at' $f), card at most $(grep -oE '[0-9]+ of [0-9]+ MiB on the card' $f | sort -n | tail -1)"
grep "stood still" $f | grep -vE "frame ([0-9]{1,3}|1[0-4][0-9]{2}) took" | sed -E 's/.*stood still: //' | cut -c1-240; grep " WARN " $f | sed -E 's/^[^ ]+ +WARN +//; s/0x[0-9a-f]+/0x_/g; s/[0-9]{3,}/N/g; s/file=.*//' | cut -c1-150 | sort | uniq -c | sort -rn | head -8
