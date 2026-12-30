import re,sys,collections as C
N={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
def load(f):
    L=[l for l in open(f,encoding='utf8',errors='replace').read().split('\n') if re.match(r'\d+\.\d+ ',l)]; ids=[]; 
    for l in L:
        i=int(l.split('.')[0])
        if i not in ids: ids.append(i)
    out=[[] for _ in ids]
    for l in L:
        r=set();w=set(); t=re.search(r'TO \[(.*?)\]',l)
        for x in (t[1].split() if t else ()):
            m=re.match(r'(tex\d+):(\w+)',x)
            if m: (r if m[2]=='DepthRead' else w).add(m[1])
        for k,rest in re.findall(r' ([tubr][\d.]+)=(buffer 0x[0-9a-f]+\+0x[0-9a-f]+|tex\d+|0x[0-9a-f]+(?:\+0x[0-9a-f]+)?|placed\([^)]*\))',l):
            m=re.match(r'tex\d+',rest)
            if m: (w if k[0]=='u' else r).add(m[0]); continue
            m=re.search(r'(0x[0-9a-f]+)\+(0x[0-9a-f]+)',rest)
            if m: (w if k[0]=='u' else r).add((int(m[1],16),int(m[1],16)+int(m[2],16)))
            else:
                m=re.search(r'(0x[0-9a-f]+)\)?$',rest); 
                if m: (w if k[0]=='u' else r).add((int(m[1],16),int(m[1],16)+64))
        m=re.search(r' copy (\S+) <- (.*?)(?: |$)',l)
        if m:
            for x,s in ((m[1],w),(m[2],r)):
                if x.startswith('0x'): s.add((int(x,16),int(x,16)+64))
        c=re.search(r'cs=([0-9a-f]{16})',l); name=(re.sub(r'_[0-9a-f]{8}$','',N.get(c[1],c[1])) if c else 'draw '+(t[1][:40] if t else l[10:60]))
        out[ids.index(int(l.split('.')[0]))].append((name,r,w))
    return out
def hits(a,b):
    """what a writes that b touches"""
    s={x for x in a if isinstance(x,str)}&{x for x in b if isinstance(x,str)}; A=sorted(x for x in a if not isinstance(x,str)); B=[x for x in b if not isinstance(x,str)]
    return s|{x for x in B if any(y[0]<x[1] and x[0]<y[1] for y in A)}
if __name__=='__main__':
    F=load(sys.argv[1]); K=len(F); tail=F[K-3]+F[K-2]+F[K-1]; before=F[K-4]
    print('tail',len(tail),'commands'); acc=set()
    use=C.defaultdict(list)
    for n,r,w in tail:
        for x in r|w: use[x].append(n)
    for k in range(0,20):
        wr=set().union(*[w for _,_,w in F[k]]) if F[k] else set(); rd=set().union(*[r for _,r,_ in F[k]]) if F[k] else set(); tw=set().union(*[w for _,_,w in tail])
        h=hits(wr,set(use)); g=hits(tw,rd)
        print('list %2d, %4d commands: writes what the tail uses: %s | reads what the tail writes: %s'%(k,len(F[k]),{(x if isinstance(x,str) else hex(x[0])):sorted(set(use.get(x,['?'])))[:3] for x in list(h)[:8]} or '-',[(x if isinstance(x,str) else hex(x[0])) for x in list(g)[:8]] or '-'))
