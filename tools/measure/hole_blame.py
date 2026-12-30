"""What the sending thread does while the card has nothing (12/26): all holes of the main queue, the part before the next work was handed in.
usage: hole_blame.py <...-dxg.gz> <pack.pkl> [min ms=0.5] [thread=submit-ahead] [rows=16]"""
import sys,re
src=open(__file__.replace('hole_blame.py','gpu_holes.py'),encoding='utf-8').read(); A=sys.argv
least_=float(A[3]) if len(A)>3 else .5; WHO=A[4] if len(A)>4 else 'submit-ahead'; R=int(A[5]) if len(A)>5 else 16
sys.argv=[A[0],A[1],A[2],'0',str(least_)]; exec(src[:src.index("for d,a,b,q,th in H[:rows]:")])
tid=next(t for t,x in N.items() if WHO in (x or '')); HL=[(a,max(a,min(q,b))) for d,a,b,q,th in H if q>a]; T=sum(b-a for a,b in HL)
print('%d holes where the work was handed in late: %.2f ms a frame; thread %s'%(len(HL),T/1e3/n,N[tid]))
run=0; S=C.Counter(); L=C.Counter(); W=C.Counter(); NC=C.Counter(); allrun=sum(1 for x in sm[tid])
OUR=lambda x:FN[x].startswith('larp-134')
for a,b in HL:
    e=ev[tid]; i=bisect.bisect_left(e,(a,)); on=a if i and e[i-1][1] else None; last=a
    for t,k in e[i:]:
        if k:
            s=[x for x in st.get((t,tid)) or () if OUR(x)][:7]; w=min(t,b)-last
            nm=next((g(x) for x in s if not re.search(r'std::|core::|alloc::|parking|larp_core::sync',FN[x])),'?'); W[nm]+=w; NC[nm]+=1; on=t
            if t>=b: on=None; break
        else:
            if on is not None: run+=min(t,b)-on
            on=None; last=t
            if t>=b: break
    else:
        pass
    if on is not None and on<b: run+=b-on
    j=bisect.bisect_left(sm[tid],a); m_=sm[tid][j:bisect.bisect_right(sm[tid],b)]
    for x in m_:
        seen=set(); f=[y for y in st.get((x,tid)) or ()]; own_=[y for y in f if OUR(y)]
        if own_: L[g(own_[0])]+=1
        elif f: L[g(f[0])]+=1
        for y in own_:
            z=g(y)
            if z not in seen: seen.add(z); S[z]+=1
tot=sum(L.values()) or 1; u=run/1e3/n/tot
print('it runs %.2f ms a frame of that and sleeps %.2f'%(run/1e3/n,(T-run)/1e3/n))
print('sleeps in:'); [print('  %.3f ms a frame %5d x  %s'%(v/1e3/n,NC[k],k)) for k,v in W.most_common(7)]
print('runs, with all below (ms a frame):'); [print('  %.3f  %s'%(v*u,k)) for k,v in S.most_common(R*2) if not re.search(r'std::|core::ops|FnOnce',k)]
print('runs, the line itself:'); [print('  %.3f  %s'%(v*u,k)) for k,v in L.most_common(R)]
