# 12/27: the recorder off the game: times one dispatch and says by function where the time goes. usage: bash recbench.sh [rounds of 2000 = 4000] [keep cells = 1]
S=@WORK@/victory-cache/scripts; X=@WORK@/victory-cache/xperf; E=$(ls -t @WORK@/runners/vodka077v5/target-dev-test/release/deps/hustler_pc-*.exe | head -1)
cd @WORK@/runners/vodka092/crates/hustler-pc; HUSTLER_BENCH_ARGUMENTS=1 HUSTLER_BENCH_ROUNDS=${1:-4000} LARP_PC_KEEP_CELLS=${2:-1} $E a_dispatch_reads_everything --nocapture --test-threads=1 > /tmp/recbench.txt 2>&1 &
sleep 2.5; powershell -NoProfile -Command "Start-Process powershell -Verb RunAs -WindowStyle Hidden -Wait -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','@WORK@/victory-cache/scripts/xperf_capture.ps1','-Seconds','4','-Name','recbench'"; wait; grep -a BENCH /tmp/recbench.txt | cut -c1-60
export _NT_SYMBOL_PATH="$(cygpath -w $(dirname $E));C:\\symbols" _NT_SYMCACHE_PATH='C:\symcache'; cd $S; py -3.11 trace_pack_fast.py $X/recbench.etl $(basename $E) $X/recbench.pkl >/dev/null 2>&1; rm -f $X/recbench*.etl
py -3.11 - $(basename $E) <<'P'
import pickle,re,sys,collections as C
D=pickle.load(open('@WORK@/victory-cache/xperf/recbench.pkl','rb')); F,st=D['F'],D['st']; own,al=C.Counter(),C.Counter(); n=0
def nm(f):
    f=f.replace(sys.argv[1]+'!','')
    for _ in range(4): f=re.sub(r'<[^<>]*>','',f)
    return f[-84:]
N=[nm(f) for f in F]; R={i for i,f in enumerate(N) if f.endswith('Recorder::dispatch')}
for k in D['sm']:
    v=st.get(k)
    if not v or not any(x in R for x in v): continue
    n+=1; own[N[v[0]]]+=1
    for x in {N[y] for y in v}: al[x]+=1
print(n,'samples'); print('own:'); [print('  %5.1f%% %s'%(100*c/n,f)) for f,c in own.most_common(32)]; print('with calls:'); [print('  %5.1f%% %s'%(100*c/n,f)) for f,c in al.most_common(34)]
P
# by source line too: LINES_OF='Recorder::(stage|table_again)$' bash recbench.sh
if [ -n "$LINES_OF" ]; then BASE=$(grep -a "^AT " /tmp/recbench.txt | head -1 | awk '{print $2}') EXE=hustler_pc py -3.11 src_lines.py $X/recbench.pkl 250 $E "$LINES_OF" ${ROWS:-50} 2>&1 | cut -c1-150; fi   # (250: the 4 s then read as microseconds of ... parts of the whole)
