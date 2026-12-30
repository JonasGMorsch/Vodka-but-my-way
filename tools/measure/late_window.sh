# 12/26: late_holes.py for a window of the trace. usage: bash late_window.sh <trace> <A s> <B s> [least ms] [rows]
sed "s/^H.sort(reverse=True); print/H=[h for h in H if $2e6<=h[1]<$3e6]; H.sort(reverse=True); print/" late_holes.py > $TEMP/late_window.py
nice -n 19 python $TEMP/late_window.py ../xperf/$1-dxg.gz ../xperf/$1.pkl ${4:-4} ${5:-8}
