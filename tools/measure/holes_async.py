"""12/27: the main queue's long holes while the game's own async is on: which other queue's packet ended the hole, since when that one was with the card, and whether Intel's packet ended just before it.
usage: holes_async.py <dxg.gz> [least ms=2.5]"""
import sys,io,contextlib
A=sys.argv; least=float(A[2])*1e3 if len(A)>2 else 2500; sys.argv=[A[0],A[1]]
with contextlib.redirect_stdout(io.StringIO()): exec(open('same_engine.py',encoding='utf8').read())
main=order[0]; intel=order[1]; H=[(a[1],b[0]) for a,b in zip(U[main],U[main][1:]) if least<b[0]-a[1]<15000]; print(n,'frames;',len(H),'holes of %.1f ms and more, median %.2f, %.2f ms a frame'%(least/1e3,np.median([b-a for a,b in H])/1e3,sum(b-a for a,b in H)/1e3/n))
def ends(c,t,d): return next(((s,b,e) for s,b,e in Q[c] if abs(e-t)<d),None)
W=C.Counter();rows=[]
for a,b in H:
    w=[(abs(z[2]-b),c,z) for c in order if c!=main for z in [ends(c,b,250)] if z]
    if not w: W['nobody ended there']+=1; continue
    _,c,z=min(w); i=[x for x in Q[intel] if x[2]>a-3000 and x[1]<b]; last=max((x[2] for x in i),default=None)
    W[nm[c]]+=1; before=[(nm[d],(x[1]-a)/1e3,(x[2]-a)/1e3) for d in order if d not in(main,c) for x in Q[d] if x[2]>a+200 and x[1]<b-200]
    rows.append((b-a,nm[c],(z[0]-a)/1e3,(z[1]-a)/1e3,(z[2]-a)/1e3,None if last is None else (last-z[2])/1e3,before))
print('the packet that ended the hole was of:',dict(W))
k=[r for r in rows if r[5] is not None]; print("Intel's last packet there ended before the hole's end by (ms):",np.round(np.percentile([-r[5] for r in k],[10,25,50,75,90]),2) if k else '-', 'of',len(k))
print('the packet: given to Windows, with the card, done (ms from the beginning of the hole), medians:',np.round(np.median([r[2:5] for r in rows],0),2) if rows else '')
for r in rows[::max(1,len(rows)//14)]: print('  hole %.1f: %s given %.1f, card %.1f, done %.1f | others: %s'%(r[0]/1e3,r[1],*r[2:5],'; '.join('%s %.1f..%.1f'%x for x in r[6])))
