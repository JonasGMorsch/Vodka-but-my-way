"""CPU of the list workers by function, ms a frame, whole recording (12/26). self = innermost frame of ours (driver and Windows below it counted apart).
usage: list_cost.py <...-dxg.gz> <pack.pkl> [rows=40] [thread=larp-list] [under=function regex]"""
import sys,re
A=sys.argv; src=open(__file__.replace('list_cost.py','gpu_holes.py'),encoding='utf-8').read()
sys.argv=[A[0],A[1],A[2],'0','99']; exec(src[:src.index("for d,a,b,q,th in H[:rows]:")])
R=int(A[3]) if len(A)>3 else 40; who=A[4] if len(A)>4 else 'larp-list'; U=re.compile(A[5]) if len(A)>5 else None
T_=[t for t,x in N.items() if who in (x or '')]; run=0; tot=0; slf=C.Counter(); low=C.Counter(); inc=C.Counter()
for w in T_:
    on=None
    for t,k in ev[w]:
        if k: on=t
        elif on is not None: run+=t-on; on=None
    for t in sm[w]:
        s=st.get((t,w)) or (); tot+=1
        if U and not any(U.search(FN[y]) for y in s): continue
        o=next((i for i,y in enumerate(s) if FN[y].startswith('larp-134')),None)
        if o is None: slf['(no frame of ours)']+=1; continue
        f=g(s[o]); slf[f]+=1
        if o: low[(f,FN[s[0]].split('!')[0].strip('"')[:12])]+=1
        for z in {g(y) for y in s if FN[y].startswith('larp-134')}: inc[z]+=1
u=run/1e3/n/tot
print('%d threads run %.1f ms a frame; %d samples, one is %.4f ms a frame'%(len(T_),run/1e3/n,tot,u)); 
if U: print('under %s: %.2f ms a frame'%(A[5],sum(slf.values())*u))
print('  self  of it outside our code | with all below | function')
for k,v in slf.most_common(R):
    o=' '.join('%s %.2f'%(m,x*u) for (f,m),x in low.most_common() if f==k and x*u>=.05)
    print('%6.2f  %6.2f  %s   %s'%(v*u,inc[k]*u,k,('[%s]'%o) if o else ''))
