"""Who ends the sending thread's waits for translated lists, and what that thread did meanwhile (12/26).
usage: list_late.py <...-dxg.gz> <pack.pkl> [least ms=0.3] [thread=submit-ahead] [function=wait_for_change]"""
import sys,re
A=sys.argv; src=open(__file__.replace('list_late.py','gpu_holes.py'),encoding='utf-8').read()
sys.argv=[A[0],A[1],A[2],'0','0.5']; exec(src[:src.index("for d,a,b,q,th in H[:rows]:")])
lo=float(A[3])*1e3 if len(A)>3 else 300; who=A[4] if len(A)>4 else 'submit-ahead'; RX=re.compile(A[5] if len(A)>5 else 'wait_for_change')
tid=max((t for t,x in N.items() if who in (x or '')),key=lambda t:len(ev[t])); SL=[]; last=None
for t,k in ev[tid]:
    if k:
        if last is not None and any(RX.search(FN[y]) for y in st.get((t,tid)) or ()): SL.append((last,t))
        last=None
    else: last=t
print('%d sleeps, %.2f ms a frame; by length ms: %s'%(len(SL),sum(b-a for a,b in SL)/1e3/n,{k:'%.2f'%(sum(b-a for a,b in SL if lo_<=b-a<hi)/1e3/n) for k,lo_,hi in (('<.1',0,100),('.1-.3',100,300),('.3-1',300,1e3),('1-3',1e3,3e3),('>3',3e3,1e9))}))
# merge sleeps cut by the 2 ms timeout or by single notifies: a wait is a chain of sleeps less than 60 us apart
M=[]
for a,b in SL:
    if M and a-M[-1][1]<60: M[-1][1]=b
    else: M.append([a,b])
print('%d waits after joining; %.2f ms a frame in those over %.1f ms'%(len(M),sum(b-a for a,b in M if b-a>=lo)/1e3/n,lo/1e3))
thin=[t for t,x in N.items() if re.search('thin|list|translat',x or '',re.I)]; print('list workers:',len(thin),C.Counter(re.sub(r'\d+','#',N[t]) for t in thin))
hs=[(a,b) for d,a,b,q,th in H]; hs.sort(); ha=[h[0] for h in hs]
def over(a,b):
    i=max(0,bisect.bisect_left(ha,a)-3); s=0
    for x,y in hs[i:]:
        if x>=b: break
        s+=max(0,min(y,b)-max(x,a))
    return s
def split(w,a,b):
    e=ev[w]; i=bisect.bisect_left(e,(a,)); on=bool(i and e[i-1][1]); run=rdy=0; t0=a; R=[t for t,_ in rd[w][bisect.bisect_left(rd[w],(a-3000,)):bisect.bisect_right(rd[w],(b,))]]; W=C.Counter()
    for t,k in e[i:]+[(b,2)]:
        t=min(t,b)
        if on: run+=t-t0
        else:
            q=[x for x in R if t0<=x<=t]; z=q[-1] if q else t0 if k==2 else t; rdy+=max(0,t-max(z,t0)) if q else 0; W[stack(st.get((t,w)),5)]+=max(0,(z if q else t)-t0)
        if t>=b: break
        on=k==1; t0=t
    return run,rdy,W
B=C.Counter(); NN=C.Counter(); run=rdy=slp=0; F_=C.Counter(); SW=C.Counter(); hole=0; act=[]
for a,b in M:
    if b-a<lo: continue
    i=bisect.bisect_right(rd[tid],(b,1<<60)); w=rd[tid][i-1][1] if i else None; nm=re.sub(r'\d+','#',N.get(w) or '?'); B[nm]+=b-a; NN[nm]+=1; hole+=over(a,b)
    r,y,W=split(w,a,b); run+=r; rdy+=y; slp+=b-a-r-y; SW.update(W)
    j=bisect.bisect_left(sm[w],a)
    for x in sm[w][j:bisect.bisect_right(sm[w],b)]:
        seen=set()
        for f in st.get((x,w)) or ():
            f=g(f)
            if f not in seen: seen.add(f); F_[f]+=1
        F_['#']+=1
    act.append((sum(split(z,a,b)[0] for z in thin)/(b-a),b-a))
T=sum(B.values())
print('the card stands still in %.2f ms a frame of these waits'%(hole/1e3/n))
print('ended by:',[(k,'%.2f ms'%(v/1e3/n),NN[k]) for k,v in B.most_common(6)])
print('that thread meanwhile: runs %.0f%%, ready but no processor %.0f%%, asleep %.0f%%'%(100*run/T,100*rdy/T,100*slp/T)); print('list workers running at a time in these waits: %.1f'%(sum(x*y for x,y in act)/sum(y for _,y in act)))
print('asleep in:'); [print('   %4.1f%%  %s'%(100*v/T,k[:200])) for k,v in SW.most_common(6)]
print('runs (share of its samples):'); [print('   %4.1f%%  %s'%(100*v/F_['#'],k)) for k,v in F_.most_common(46) if k!='#' and not re.search(r'std::|core::|alloc::|Thread|ntdll|FnOnce|kernel32',k)]
