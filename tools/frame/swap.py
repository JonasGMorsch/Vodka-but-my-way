"""May the block of lists S run behind the lists M (which follow it), and beside the first part of the compute behind M? Byte-exact, with arguments the card reads.
usage: swap.py <list>"""
import re,sys,collections as C,bisect
import collide
def load(f):
    import os
    objs={}; bf=f.replace('-list.txt','-buffers.txt')
    if os.path.exists(bf):
        for l in open(bf,encoding='utf8',errors='replace'):
            m=re.match(r'(0x[0-9a-f]+) \+(0x[0-9a-f]+) object (0x[0-9a-f]+)',l)
            if m: objs[m[3]]=(int(m[1],16),int(m[2],16))
    lost=C.Counter()
    # what is named by an address alone reaches to the end of the engine's buffer it lies in (the smallest that has it)
    iv=sorted(set(objs.values())); st=[a for a,_ in iv]; unk=C.Counter()
    def reach(a):
        i=bisect.bisect_right(st,a)-1; best=None
        for j in range(i,max(-1,i-60),-1):
            if iv[j][0]+iv[j][1]>a and (best is None or iv[j][1]<best[1]): best=iv[j]
        if best is None: unk['in no buffer']+=1; return a+64
        unk['in a buffer']+=1; return best[0]+best[1]
    raw=open(f,encoding='utf8',errors='replace').read(); order=[x.lstrip('c') for x in raw.split('\n',1)[0].split()[1:]]; out=C.defaultdict(list)
    depths=set(re.findall(r'(tex\d+):Depth',raw))
    for l in raw.split('\n'):
        m=re.match(r'(\d+)\.(\d+) ',l)
        if not m: continue
        T=C.defaultdict(set); B=[]   # textures: r/w ; buffers: (a,b,write)
        def buf(a,b,w):
            if a>>60 or b<=a: return
            B.append((a,b,w))
        t=re.search(r'TO \[(.*?)\]',l)
        for x in (t[1].split() if t else ()):
            q=re.match(r'(tex\d+):(\w+)',x)
            if q: T[q[1]].add('r' if q[2]=='DepthRead' else 'w')
        for k,rest in re.findall(r' ([A-Za-z]+[\d.]+)=(buffer 0x[0-9a-f]+\+0x[0-9a-f]+|tex\d+|0x[0-9a-f]+(?:\+0x[0-9a-f]+)?|placed\([^)]*\)(?:~file\d+)?)',l):
            c=k[0]
            if c in 'n': wr=collide.writes(l,k[1:]) and '~file' not in rest and not(rest in depths)
            else: wr=c=='u'
            q=re.match(r'tex\d+',rest)
            if q: T[q[0]].add('w' if wr else 'r'); 
            else:
                q=re.search(r'(0x[0-9a-f]+)\+(0x[0-9a-f]+)',rest)
                if q: buf(int(q[1],16),int(q[1],16)+int(q[2],16),wr)
                else:
                    q=re.search(r'(0x[0-9a-f]+)\)?(?:~file\d+)?$',rest)
                    if q and not int(q[1],16)>>60: buf(int(q[1],16),reach(int(q[1],16)),wr and '~file' not in rest)
        for a in re.findall(r' at (0x[0-9a-f]+)',l): buf(int(a,16),int(a,16)+32,False)
        q=re.search(r' copy (\S+) <- (\S+)',l)
        if q:
            for x,wr in ((q[1],True),(q[2],False)):
                y=re.match(r'(0x[0-9a-f]+)(?:\+(0x[0-9a-f]+|\d+))?',x)
                if y and y[1] in objs: a,n=objs[y[1]]; buf(a,a+n,wr)
                elif y and ' <- ' in l and not y[2]: lost[y[1]]+=1
                elif y: buf(int(y[1],16),int(y[1],16)+(int(y[2],0) if y[2] else 64),wr)
                elif x.startswith('tex'): T[re.match(r'tex\d+',x)[0]].add('w' if wr else 'r')
        c=re.search(r'cs=([0-9a-f]{16})',l); name=(re.sub(r'_[0-9a-f]{8}$','',collide.N.get(c[1],c[1])) if c else re.sub(r'^\S+ \S+ \S+ ','',l)[:70])
        out[m[1]].append((name,T,B,int(m[2]),bool(t)))
    print('named by address alone:',dict(unk))
    if lost: print('copies whose buffer nobody knows:',dict(lost.most_common(5)),sum(lost.values()))
    return [out.get(x,[]) for x in order]
def clash(a,b):
    """what a and b cannot both touch in either order"""
    h=[]
    for t in a[1]:
        if t in b[1] and ('w' in a[1][t] or 'w' in b[1][t]): h.append((t,'/'.join(sorted(a[1][t])),'/'.join(sorted(b[1][t]))))
    return h
def report(X,Y,big=0x400000):
    """all pairs of commands of X and Y that clash, X before Y"""
    out=C.Counter();ex={}
    # textures
    tx=C.defaultdict(lambda:[None,None])
    for c in X:
        for t,m in c[1].items():
            for q in m: tx[t][q=='w']=tx[t][q=='w'] or c[0]
    for c in Y:
        for t,m in c[1].items():
            if t in tx:
                r,w=tx[t]
                if 'w' in m and (r or w) or w: out[('tex',t,(w or r)[:34],c[0][:34],'w' if w else 'r','w' if 'w' in m else 'r')]+=1
    ev=[]
    for side,L in ((0,X),(1,Y)):
        for i,c in enumerate(L):
            for a,b,w in c[2]: ev.append((a,b,w,side,i))
    ev.sort(); act=[]
    for a,b,w,s,i in ev:
        act=[x for x in act if x[1]>a]
        for a2,b2,w2,s2,i2 in act:
            if s2!=s and (w or w2):
                x,y=((i2,w2),(i,w)) if s2==0 else ((i,w),(i2,w2))
                out[('buf',hex(max(a,a2))+'+'+hex(min(b,b2)-max(a,a2)),X[x[0]][0][:34],Y[y[0]][0][:34],'w' if x[1] else 'r','w' if y[1] else 'r')]+=1
        act.append((a,b,w,s,i))
    return out
if __name__=='__main__':
    L=load(sys.argv[1]); mask=next(i for i,l in enumerate(L) for c in l if c[0].startswith('CS_ShadowRenderTiledCascades'))
    lm=[k for k,c in enumerate(L[mask]) if c[0].startswith('CS_ComputeMinMax')][0]
    dep=C.Counter()
    for i in range(mask):
        for c in L[i]:
            if c[4] and len(c[1])>=1 and set.union(*c[1].values())&{'w'}:
                ts=[t for t,m in c[1].items() if 'w' in m]
                if len(ts)==1 and ts[0] in [t for t,m in L[mask][lm][1].items()]: dep[i]+=1
    S=sorted(i for i in dep if dep[i]>5); s0,s1=S[0],S[-1]+1   # (and the one behind them, whose culling shares their buffers)
    M=list(range(s1+1,mask-1)); print('S',(s0,s1),'M',M,'light',mask-1,mask,'cut at',lm)
    X=[c for i in range(s0,s1+1) for c in L[i]]
    for nm,Y in (('M',[c for i in M for c in L[i]]),('light',L[mask-1]+L[mask][:lm])):
        o=report(X,Y); print('==',nm,len(Y),'commands; clashes',len(o))
        for k,v in o.most_common(30): print('  ',v,k)
