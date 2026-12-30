#!/bin/bash
# Translate the 60 heavy compute shaders offline with the given env settings,
# compile them with rga, and print mean VGPRs and scratch against the game's
# cached translations.  Usage: xl_variant.sh <tag> [VAR=value ...]
# Optional TRANSLATE=<exe> picks another translate_dir build.
set -e
tag=$1; shift
C=@WORK@/victory-cache
W='@WORK@\victory-cache'
T=${TRANSLATE:-@WORK@/runners/revictory-next/target-tools/release/examples/translate_dir.exe}
rm -rf $C/rga/xl/v-$tag
env "$@" $T "$W\\shaders-v2" "$W\\rga\\xl\\v-$tag" "$W\\rga\\xl\\h60.txt" >/dev/null 2>&1
for n in $(cat $C/rga/xl/h60.txt); do cp $C/shaders-v2/${n%%.*}.rs $C/rga/xl/v-$tag/; done
RGA_THREADS=36 python $C/scripts/rga_regs.py "$W\\rga\\xl\\v-$tag" "$W\\rga\\xl\\v-$tag\\out" "$W\\rga\\console-v2.tsv" compute >/dev/null 2>&1
python - "$C/rga/xl/v-$tag/regs.tsv" "$C/rga/xl/g/regs.tsv" "$tag" <<'EOF'
import csv, sys, statistics
def load(p): return {r['hash']: r for r in csv.DictReader(open(p, encoding='utf-8'), delimiter='\t')}
v, g = load(sys.argv[1]), load(sys.argv[2])
i = lambda x: int(x) if x not in ('None', '') else 0
hs = [h for h in v if h in g]
m = lambda d, k: statistics.mean(i(d[h][k]) for h in hs)
print(f"{sys.argv[3]:>14}: vgprs {m(v,'vgprs'):.0f} (game cached {m(g,'vgprs'):.0f}), scratch {m(v,'scratch'):.0f} (cached {m(g,'scratch'):.0f}), at 256: {sum(i(v[h]['vgprs'])>=256 for h in hs)}, n={len(hs)}")
EOF
