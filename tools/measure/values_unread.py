"""12/27: what the mesh programs of the geometry pass hand on and what the pixel programs behind them read, by draws, threads and triangles of a written-down frame.
usage: values_unread.py <pack> <list.txt> [pairs=14]"""
import re,sys,os,subprocess,collections as C,concurrent.futures as F
import regs,join_ms
PACK=sys.argv[1]; f,rows=regs.rows(PACK); O='@WORK@/victory-cache/rga/join/sig'; os.makedirs(O,exist_ok=True); DX=join_ms.DX
P=C.defaultdict(lambda:[0,0,0,0])
for l in open(sys.argv[2],encoding='utf8',errors='replace'):
    m=re.search(r' TO \[([^\]]*)\]',l); q=re.search(r'COUNTS vertices \d+ groups (\d+) triangles (\d+) clipped \d+ pixels (\d+)',l); k=re.search(r'ms=(\w+) ps=(\w+)',l)
    if not(m and q and k) or m[1].count(':Target')<5: continue
    x=P[k[1],k[2]]; x[0]+=1; x[1]+=int(q[1]); x[2]+=int(q[2]); x[3]+=int(q[3])
def dump(h,st):
    k=next((k for k in ((int(h,16),st,0),(int(h,16),st,1)) if k in rows),None)
    if not k: return None
    p='%s/%s.dxil'%(O,h); open(p,'wb').write(regs.code(open(PACK,'rb'),rows[k])); return subprocess.run([DX,'-dumpbin',p.replace('/','\\')],capture_output=True,text=True,errors='replace').stdout
def table(t,name):
    i=t.find('; %s signature:'%name); r=[]
    for l in t[i:].split('\n')[4:]:
        m=re.match(r'; (\S+)\s+(\d+)\s+([xyzw ]{4,6}?)\s+(\d+|NONE)\s+(\S+)\s+(\S+)\s*([xyzw ]*)$',l)
        if not m: break
        r.append((m[1],int(m[2]),len(m[3].replace(' ','')),m[7].replace(' ','')))
    return r
def one(kv):
    (ms,ps),x=kv; a,b=dump(ms,4),dump(ps,2)
    if not a or not b: return kv,None
    out=[r for r in table(a,'Output') if not r[0].upper().startswith('SV_POSITION')]; inn={r[:2]:r for r in table(b,'Input')}
    unread=[r for r in out if r[:2] not in inn or not inn[r[:2]][3]]; comps=sum(r[2] for r in out); used=sum(len(inn[r[:2]][3]) for r in out if r[:2] in inn)
    need=-(-used//4); return kv,(len(out),len(unread),comps,used,need)
if __name__=='__main__':
    with F.ThreadPoolExecutor(16) as ex: R=list(ex.map(one,P.items()))
    T=[0]*4; n=0
    for (k,x),r in R:
        if r:
            for i,v in enumerate((r[0],r[0]-r[1],r[4])): T[i]+=v*x[2]
            n+=x[2]
    print('%d pairs, %d triangles; by triangles: %.1f values handed on, %.1f of them read at all, %.1f would do if packed'%(len(R),n,T[0]/n,T[1]/n,T[2]/n))
    for (k,x),r in sorted(R,key=lambda r:-r[0][1][2])[:int(sys.argv[3]) if len(sys.argv)>3 else 14]: print(k[0],k[1],'draws %d triangles %d'%(x[0],x[2]),'values %d, unread %d, numbers %d, read %d, packed %d'%r if r else 'not found')
    # what packing is worth, by the bench of 12/27 (triangles_cost.rs, seen and hidden triangles of 1.5 pixels)
    import bisect
    X=[0,4,6,8,11,14,20]; SEEN=[1.0,1.013,1.049,1.359,2.083,2.488,3.3]; HID=[.84,.843,.844,1.038,1.414,1.788,2.5]
    def c(Y,v): i=min(max(bisect.bisect_right(X,v)-1,0),len(X)-2); return Y[i]+(Y[i+1]-Y[i])*(v-X[i])/(X[i+1]-X[i])
    now=pk=0; best=[]
    for (k,x),r in R:
        if r: Y=SEEN if x[3] else HID; a,b=c(Y,r[0])*x[2]/1e6,c(Y,r[4])*x[2]/1e6; now+=a; pk+=b; best.append((a-b,k))
    best.sort(reverse=True); print('by the bench: triangles %.2f ms now, %.2f packed: %.2f ms less; the first 10 pairs give %.2f, the first 30 %.2f'%(now,pk,now-pk,sum(b[0] for b in best[:10]),sum(b[0] for b in best[:30])))
