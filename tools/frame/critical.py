"""How short the frame could be. usage: critical.py <list> <victory.log>
The commands in the order the lists RAN, with the card's times shared out as in chain2.py. Three rules:
 all   : read after write, write after read, write after write
 copies: only read after write (every overwrite gets a place of its own)
 old   : as copies, and what is kept from frame to frame may be read one frame old (cut at the named programs)"""
import sys,io,contextlib,collections as C,re
src=open('chain2.py',encoding='utf8').read().split("# passes:")[0]
with contextlib.redirect_stdout(io.StringIO()) as o: exec(src)
print(o.getvalue().strip())
n=len(cmds); w=[cost(c[1]) for c in cmds]; KR=[set(keys(c[2])) for c in cmds]; KW=[set(keys(c[3])) for c in cmds]
isd=[c[1].startswith('draw') for c in cmds]
def path(raw_only=False,cut=None,draws_serial=True):
    lw={};lr={};fin=[0]*n;prv=[-1]*n;ld=-1
    for k in range(n):
        p=[lw[x] for x in KR[k] if x in lw and not(cut and cut(lw[x],k))]
        # a target written by many draws is filled by all of them: not a wait, but order on one queue
        if not raw_only: p+=[lw[x] for x in KW[k] if x in lw]+[lr[x] for x in KW[k] if x in lr]
        elif not isd[k]: p+=[lw[x] for x in KW[k]&KR[k] if x in lw]
        if isd[k] and draws_serial and ld>=0: p.append(ld)
        q=max(p,key=lambda j:fin[j],default=-1); fin[k]=w[k]+(fin[q] if q>=0 else 0); prv[k]=q
        for x in KR[k]:
            if x not in lr or fin[k]>fin[lr[x]]: lr[x]=k
        for x in KW[k]:
            if x not in lw or fin[k]>=fin[lw[x]] or not raw_only: lw[x]=k
        if isd[k]: ld=k
    e=max(range(n),key=lambda k:fin[k]); ch=[]
    k=e
    while k>=0: ch.append(k); k=prv[k]
    return fin[e],ch[::-1],fin
def show(t,r):
    f,ch,_=r; print('\n== %s: %.2f ms (sum %.2f)'%(t,f,sum(w))); g=[]
    for k in ch:
        nm='draws' if isd[k] else cmds[k][1][:44]
        if g and g[-1][0]==nm: g[-1][1]+=w[k];g[-1][2]+=1
        else: g.append([nm,w[k],1,cmds[k][0]])
    for a in g:
        if a[1]>=.12: print('   %5.2f ms %4dx list %2d %s'%(a[1],a[2],a[3],a[0]))
show('all',path()); show('copies',path(True))
if len(sys.argv)>3:
    pat=re.compile(sys.argv[3],re.I)
    show('old: '+sys.argv[3],path(True,lambda a,b:bool(pat.search(cmds[a][1])) and not pat.search(cmds[b][1])))
