"""One or more frames as text: what each group of threads did per half millisecond (12/24). usage: timeline_frame.py <pack> <start ms> <length ms>"""
import sys,pickle,collections,re
D=pickle.load(open(sys.argv[1],'rb')); a=float(sys.argv[2]); L=float(sys.argv[3]); N=D['names']; T0=D['cs'][0][0]; W={27876,55840,7492,50792,47396,43680,55644,3348}; REC={42120,45532,33900,16500,55524}
def g(t):
    if t in W: return 'workers8'
    if t in REC: return 'pool5'
    n=N.get(t); 
    if n is None: return None
    if n in ('Unknown',''): return {40296:'sound',31528:'g31528',45928:'g45928'}.get(t,'game rest')
    return re.sub(r'[\s_#:-]*\d+$','',n)
B=500; on={}; H=collections.defaultdict(collections.Counter); s=T0+a*1000; e=s+L*1000
for t,new,old,cpu,why in D['cs']:
    if old in on:
        b=max(on.pop(old),s); k=g(old)
        while b<min(t,e): q=min(t,e,s+(int((b-s)//B)+1)*B); H[k][int((b-s)//B)]+=q-b; b=q
    if N.get(new) is not None: on[new]=t
    if t>e+20000: break
n=int(L*1000/B); print('%-14s '%'ms'+''.join('%-10d'%(i*B//1000) for i in range(0,n,10)))
for k,c in sorted(H.items(),key=lambda x:-sum(x[1].values()))[:16]: print('%-14s '%k[:14]+''.join((lambda v: ' ' if v<.15 else '.' if v<.6 else '%d'%round(v) if v<9.5 else '+')(c[i]/B) for i in range(n)))
