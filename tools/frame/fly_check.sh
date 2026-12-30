# one flight with frames written down, then what matters of it. usage: fly_check.sh <build> <track> <out>
cd @WORK@/GTA6/PrivateBuildV8/cache/loop-fly; rm -f $3/f-*; date; powershell -NoProfile -ExecutionPolicy Bypass -File shade-fly.ps1 -Build $1 -Track $2 -Out $3; date
D=$(ls -td work/runs/*/ | head -1); echo $D; grep -E " ERROR |device is gone" $D/victory.log | head -5 | cut -c1-250; grep -oE "lighting beside, with shadow maps[^;]*" $D/victory.log | tail -1; grep -c "stood still" $D/victory.log
for f in $3/f-*-list.txt; do [ $(stat -c %s $f) -gt 100000 ] && { echo "## $f"; py -3.11 shade_check.py $f | grep -v "^named\|^copies" | grep -v '^CLASH\|^   ' | cut -c1-240 | head; timeout 60 py -3.11 same_data.py $f | grep -v '^named\|^copies' | cut -c1-240 | head -14; }; done
