"""All waits of the main thread together (12/26): which jobs its chains are made of, ms a turn, with how long one run of each is and how many run a turn.
A job that is long on the chain and runs once is to be split or shortened; one that runs often beside others is not. usage: chain_total.py <jobs.bin> [rows]"""
import sys,io,contextlib
src=open(__file__.replace('chain_total.py','job_path.py'),encoding='utf-8').read(); path=sys.argv[1]; ROWS=int(sys.argv[2]) if len(sys.argv)>2 else 40
sys.argv=['x',path]; g={'__file__':__file__}
with contextlib.redirect_stdout(io.StringIO()): exec(src,g)
tot,turns,hz,R,nm,Co=[g[k] for k in('tot','turns','hz','R','nm','Co')]; z=hz/1e3*turns
run=Co.Counter(); wait=Co.Counter(); where=Co.defaultdict(Co.Counter)
for k,T in tot.items():
    for a,c in T[1].items(): run[a]+=c; where[a][g['rva'](k)]+=c
    for a,c in T[2].items(): wait[a.split(' (prio')[0]]+=c
D=Co.defaultdict(list)
for r in R: D[nm(r)].append(int(r[1])-int(r[0]))
print('%d turns; the main thread waits %.2f ms a turn; on its chains jobs run %.2f and stand in line %.2f'%(turns,sum(T[3] for T in tot.values())/z,sum(run.values())/z,sum(wait.values())/z))
print(' chain ms  in line ms | runs/turn  median us   p95 us  all ms/turn | job (waits it is behind)')
for a,c in run.most_common(ROWS):
    d=sorted(D.get(a,[])); n=len(d); us=hz/1e6
    print(' %7.3f   %7.3f   | %8.1f  %8.1f %8.1f  %8.2f    | %s  (%s)'%(c/z,wait[a]/z,n/turns,d[n//2]/us if n else 0,d[int(n*.95)]/us if n else 0,sum(d)/z,a,', '.join('%s %d%%'%(w,100*x/c) for w,x in where[a].most_common(2))))
