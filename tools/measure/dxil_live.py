"""12/28: how many values are alive at each place of a DXIL listing (dxc -dumpbin), and what they are at the fullest. usage: dxil_live.py <file.ll>"""
import re,sys,collections
S=open(sys.argv[1]).read(); fn=S[S.index('define void'):]; fn=fn[:fn.index('\n}')]; L=fn.split('\n')[1:]
B=collections.OrderedDict(); cur='0'; B[cur]=[]
for l in L:
    m=re.match(r'; <label>:(\d+)',l) or re.match(r'([\w.]+):',l)
    if m: cur=m[1]; B[cur]=[]; continue
    l=l.split(' ;')[0].strip()
    if l: B[cur].append(l)
D={}; U={}; W={}
def wide(t): return 0 if t.startswith(('i1 ','br','%dx.types.Handle')) else 1
I=[]; bb={}
for b,ls in B.items():
    bb[b]=[]
    for l in ls:
        m=re.match(r'%([\w.]+) = (.*)',l); d=m[1] if m else None; r=m[2] if m else l; ops=re.findall(r'%([\w.]+)',r); k=len(I); I.append((d,r,[o for o in ops if not o.startswith('dx.types')],b)); bb[b].append(k)
        if d: D[d]=k
        w=0
        if d:
            if r.startswith(('phi ','extractvalue','load','bitcast','select','zext','sext','trunc')) or re.match(r'(add|sub|mul|and|or|xor|shl|lshr|ashr|fadd|fsub|fmul|fdiv|ui|si|fp|ptr)',r): w=2 if re.search(r'\bi64\b|\bdouble\b',r[:20]) else 1
            elif 'call float' in r or 'call i32' in r or 'call half' in r: w=1
            elif 'call %dx.types.ResRet' in r: w=4
            if re.match(r'(phi i1|icmp|fcmp)',r) or ' i1 ' in r[:14] : w=0
        W[d]=w
succ={b:re.findall(r'label %([\w.]+)',B[b][-1]) for b in B}
phi=collections.defaultdict(set); inn={b:set() for b in B}; out={b:set() for b in B}
for d,r,o,b in I:
    if r.startswith('phi'):
        for v,p in re.findall(r'\[ ([^,]+), %([\w.]+) \]',r):
            if v.startswith('%'): phi[p].add(v[1:])
ch=True
while ch:
    ch=False
    for b in reversed(list(B)):
        o=set(phi[b])
        for s in succ[b]: o|=inn.get(s,set())
        n=set(o)
        for k in reversed(bb[b]):
            d,r,u,_=I[k]; n.discard(d)
            if not r.startswith('phi') : n|={x for x in u if x in D}
        if o!=out[b] or n!=inn[b]: out[b],inn[b]=o,n; ch=True
# (a load of four of which only one is taken counts by its parts)
best=(0,)
P=[]
for b in B:
    n=set(out[b])
    for k in reversed(bb[b]):
        d,r,u,_=I[k]; c=sum(W[x] for x in n); P.append((k,c,b)); 
        if c>best[0]: best=(c,k,b,set(n))
        n.discard(d)
        if not r.startswith('phi'): n|={x for x in u if x in D}
c,k,b,n=best; print('blocks',len(B),'instructions',len(I),'; fullest: %d values of 32 bits at instruction %d in block %s'%(c,k,b)); kinds=collections.Counter()
for x in n:
    if W[x]: r=I[D[x]][1]; kinds[re.sub(r'%[\w.]+|\d+','#',r)[:60]]+=W[x]
print(kinds.most_common(12)); P.sort(); big=[p for p in P if p[1]>c*.75]; print('above three quarters of it from %d to %d (%d places)'%(big[0][0],big[-1][0],len(big))); print(' '.join('%d'%max(q[1] for q in P[i:i+max(1,len(P)//40)]) for i in range(0,len(P),max(1,len(P)//40))))
