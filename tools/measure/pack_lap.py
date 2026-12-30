"""12/26: the card's time by program in timed laps (ddc) with an old and a new pack, the changed programs beside the unchanged ones as a measure of the laps themselves.
usage: pack_lap.py <choice file of the changed> <runs with old,with,commas> <runs with new>"""
import re,sys,collections as C,statistics as st
B='@WORK@/GTA6/PrivateBuildV6/benchmarks/'; W=[l.split()[0] for l in open(sys.argv[1]) if l.strip() and l[0]!='#']
def lap(run):
    S=C.Counter(); n=0; w=g=0
    for l in open(B+run+'/victory.log',encoding='utf8',errors='replace'):
        if "card's time per frame over" not in l: continue
        m=re.search(r'worked ([\d.]+) ms of ([\d.]+)',l)
        if float(m[1])<20: continue
        f=float(re.search(r'over (\d+) frames',l)[1]); n+=f; w+=f*float(m[1]); g+=f*float(m[2])
        for ms,x,h in re.findall(r'\| ([\d.]+) ms \(([\d.]+)x\) (?:cs=([0-9a-f]{16})|[^|]*)',l):
            S[h or 'draws and other']+=f*float(ms)
    return {k:v/n for k,v in S.items()},w/n,g/n,int(n)
O,N=([lap(r) for r in a.split(',')] for a in sys.argv[2:4])
for t,X in(('old',O),('new',N)):
    for x in X: print(t,'worked %.2f ms, with gaps %.2f, %d frames; the changed %.3f, other compute %.3f'%(x[1],x[2],x[3],sum(x[0].get(h,0) for h in W),sum(v for k,v in x[0].items() if len(k)==16 and k not in W)))
a=lambda X,h:st.mean(x[0].get(h,0) for x in X); tot=[0,0]
for h in sorted(W,key=lambda h:-a(O,h)):
    o,n=a(O,h),a(N,h); tot[0]+=o; tot[1]+=n; print('%s %.3f -> %.3f ms %+5.1f%%   %s | %s'%(h,o,n,100*(n/o-1) if o else 0,' '.join('%.3f'%x[0].get(h,0) for x in O),' '.join('%.3f'%x[0].get(h,0) for x in N)))
print('all changed %.3f -> %.3f ms (%+.1f%%)'%(*tot,100*(tot[1]/tot[0]-1)))
U=[k for k in O[0][0] if len(k)==16 and k not in W and all(k in x[0] for x in O+N)]; o,n=(sum(a(X,k) for k in U) for X in(O,N)); print('%d unchanged programs named in all laps: %.3f -> %.3f ms (%+.1f%%)'%(len(U),o,n,100*(n/o-1)))
