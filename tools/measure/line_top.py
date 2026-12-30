"""Hottest source lines of our exe, outermost function first, ms per frame. (12/23)
usage: py -3.11 -I line_top.py <exe with pdb beside> <rows> <fps:dump.txt> [more fps:dump...]   (dumps: prof_at_flight)
Prints functions, and under each its lines by the innermost place in the source."""
import sys,re,subprocess,collections as C
from concurrent.futures import ProcessPoolExecutor
def read(a):
    fps,p=a.split(':',1); R=C.Counter(); base=None; t0=t1=None
    for l in open(p,encoding='utf-8',errors='replace'):
        k=l[:40]
        if 'SampledProfile' in k:
            q=l.split(',',5)
            if q[1].strip().isdigit():
                t1=int(q[1]); t0=t0 or t1
                if 'larp-134-v6.exe (' in q[2]: R[int(q[4],16)]+=1
        elif base is None and 'I-DC' in k and 'larp-134-v6.exe"' in l: base=int(re.search(r'\),\s*(0x[0-9a-f]+)',l)[1],16)
    u=.25/((t1-t0)/1e6*float(fps)); return {x-base:c*u for x,c in R.items() if 0<=x-base<0x8000000}
if __name__=='__main__':
    exe,rows,D=sys.argv[1],int(sys.argv[2]),sys.argv[3:]
    G=C.Counter()
    with ProcessPoolExecutor(4) as P:
        for r in P.map(read,D):
            for k,v in r.items(): G[k]+=v/len(D)
    import os; from concurrent.futures import ThreadPoolExecutor
    # env ADDRS: only that many of the hottest addresses (a fat LTO pdb answers slowly); 30 lookups side by side
    most=int(os.environ.get('ADDRS','0')); A=sorted(a for a,_ in (G.most_common(most) if most else G.items())); N=30
    print('resolving %d of %d addresses, %.1f of %.1f ms'%(len(A),len(G),sum(G[a] for a in A),sum(G.values())))
    def sym(q): return subprocess.run([r'C:\Program Files\LLVM\bin\llvm-symbolizer.exe','--obj='+exe,'--relative-address','--functions=short','--output-style=LLVM'],input='\n'.join(hex(a) for a in q)+'\n',capture_output=True,text=True,creationflags=0x40).stdout.rstrip('\n')
    with ThreadPoolExecutor(N) as P: T='\n\n'.join(P.map(sym,[A[k*len(A)//N:(k+1)*len(A)//N] for k in range(N)]))
    F=C.Counter(); L=C.defaultdict(C.Counter)
    for a,b in zip(A,T.split('\n\n')):
        q=b.strip().split('\n')
        if len(q)<2: continue
        f=q[-2]; F[f]+=G[a]
        # innermost place in our own crates
        at=next((x for x in q[1::2] if 'crates' in x or 'apps' in x),q[1]); m=re.search(r'([^\\/]+):(\d+):\d+$',at); s='%s:%s'%(m[1],m[2]) if m else at
        L[f][s+(' ('+q[0][:28]+')' if q[0]!=f else '')]+=G[a]
    print('ours %.1f ms/frame'%sum(F.values()))
    for f,v in F.most_common(rows): print('%6.2f %s'%(v,f[:70])); print('        '+'  '.join('%s %.2f'%(k,x) for k,x in L[f].most_common(9)))
