# 12/27: waits for three.sh's second pass, makes the sun tiles' other form over its result, checks both, then zips. Stops with a word if anything is wrong.
P=@WORK@/victory-cache/rga/packtest; W=@WORK@/victory-cache/rga/packtest; N=@WORK@/to-team/vodka-v7-rdna3-20261227; S=@WORK@/victory-cache/scripts; O="$1"
for i in $(seq 1 300); do grep -q "^over: exit" "$O" && break; sleep 3; done
grep "^over: exit\|chosen programs\|written by hand:" "$O" | cut -c1-200; grep -q "^over: exit 0" "$O" && [ -s $P/render-rdna3.pack ] && [ -s $P/render-rdna3.pipelines ] || { echo "SECOND PASS NOT GOOD: no zip"; exit 1; }
cd $P; printf '2f03a2df10503cef 3\n9991e29feaa26e3e 3\n' > sun.txt
LARP_PROMOTE_BINDINGS=0 LARP_AMD_FAST_FP=1 LARP_KILLS_GO_ON=all RUST_LOG=error py -3.11 $S/lastcore.py $N/bin/make-pack.exe --card rdna3 --threads 2 --over $W/render-rdna3.pack --choice $W/sun.txt --apart $W/sun-tiles $W/../../../GTA6/PrivateBuildV6/cache/pipelines/created-shaders.bin $W/none.pack 2>&1 | grep "failed\|SWAP" | cut -c1-160
[ "$(ls sun-tiles/*.dxil 2>/dev/null | wc -l)" = 2 ] || { echo "SUN TILES NOT MADE: no zip"; exit 1; }
py -3.11 -I - <<'P2'
import struct
def rows(p):
    f=open(p,'rb'); n=struct.unpack_from('<I',f.read(16),8)[0]; return {(struct.unpack_from('<Q',r,0)[0],r[8],r[9]) for r in (f.read(56) for _ in range(n))}
W='@WORK@/victory-cache/rga/packtest/'; a,b=rows(W+'base-rdna3.pack'),rows(W+'render-rdna3.pack'); m=[int(x,16) for x in open(W+'refused.txt').read().split()]
print('programs: first tool %d, finished %d, same list: %s; of the 57 in the finished file: %d'%(len(a),len(b),a==b,sum((h,3,0) in b for h in m))); assert a==b and all((h,3,0) in b for h in m)
P2
[ $? = 0 ] || { echo "PROGRAMS MISSING: no zip"; exit 1; }
cd @WORK@; ls $N/bin/config.ps1 $N/data-test 2>/dev/null && { echo "test files in the folder: no zip"; exit 1; }
py -3.11 $S/lastcore.py py -3.11 $S/pack_zip.py $N; ls -la --time-style=+%H:%M $N.zip $N.zip.sha256; date +%T
