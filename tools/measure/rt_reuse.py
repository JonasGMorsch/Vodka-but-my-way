"""Could an unpacked structure be a copy of the quick build made before it? (12/26) usage: rt_reuse.py <victory.log of lbm> [last s=40]"""
import re,sys,collections as C,bisect
keep=float(sys.argv[2]) if len(sys.argv)>2 else 40
sec=lambda l:(lambda t:int(t[1])*3600+int(t[2])*60+float(t[3]))(re.search(r'T(\d+):(\d+):([\d.]+)Z',l))
geo=re.compile(r'vertices=(\d+) vfmt=(\d+) ib=0x([0-9a-f]+) indices=(\d+)')
E=[]; end=0
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    if 'rt build: bottom' in l:
        m=re.search(r'flags=0x([0-9a-f]+) descs=(\d+) dest=0x([0-9a-f]+)\+0x([0-9a-f]+)',l); s=sec(l); end=s
        g=geo.findall(l); E.append(('b',s,int(m[1],16),int(m[3],16),int(m[4],16),tuple((a,b,d) for a,b,_,d in g),tuple(c for _,_,c,_ in g),tuple(re.findall(r'vb=0x([0-9a-f]+)',l))))
    elif 'rt call: copy' in l:
        m=re.search(r'([0-9a-f]+)>([0-9a-f]+) mode=(\w+)',l); s=sec(l); E.append(('c',s,int(m[1],16),int(m[2],16)))
writes=[]   # (dest,size,n) in order
last=C.defaultdict(list); R=C.Counter(); T=C.Counter(); live={}; order=C.defaultdict(list)
PAGE=1<<16
def write(d,z,n):
    for p in range(d//PAGE,(d+max(z,1)-1)//PAGE+1): order[p].append((n,d,z))
def overwritten(d,z,n0):
    for p in range(d//PAGE,(d+max(z,1)-1)//PAGE+1):
        for n,a,b in reversed(order[p]):
            if n<=n0: break
            if a<d+z and d<a+b: return True
    return False
size={}
for n,e in enumerate(E):
    if e[0]=='c':
        src,dst=e[2],e[3]
        if src in live: live[src]['copies'].append((dst,n))
        write(dst,256,n); continue
    _,s,f,d,z,sh,ib,vb=e; tri=sum(int(x[2]) for x in sh)//3
    if f==0x14 and s>=end-keep:
        c=[q for q in last[sh] if s-q['s']<3]
        if not c: k='no quick build before it'
        else:
            q=next((q for q in reversed(c) if q['ib']==ib and q['vb']==vb),None)
            if not q: k='quick build before it, other geometry address'
            elif not overwritten(q['d'],q['z'],q['n']): k='SAME geometry, first build intact'
            elif any(not overwritten(dd,256,nn) for dd,nn in q['copies']): k='SAME geometry, only its compacted copy intact'
            else: k='SAME geometry, first build overwritten'
        R[k]+=1; T[k]+=tri
    write(d,z,n)
    if f==0xa: q=dict(s=s,d=d,z=z,n=n,ib=ib,vb=vb,copies=[]); last[sh].append(q); live[d]=q
tot=sum(T.values()) or 1
for k,c in R.most_common(): print('%6d %10d tri %3.0f%%  %s'%(c,T[k],100*T[k]/tot,k))
