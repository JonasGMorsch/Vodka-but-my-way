"""Cheap values read again far below made again there behind a hidden nought (prototype of remade.rs, on DXIL text with names, see one_row.names).
remake_text.py <in.ll> <out.dxil> [gap 6000] [int|float|both]"""
import sys,re; sys.path.insert(0,'@WORK@/victory-cache/scripts')
VAR=re.compile(r'%[a-z][\w.]*')
class Prog:
    def __init__(s,t):
        s.t=t; s.i=t.index('define void @main'); s.j=t.index('\n}\n',s.i); s.L=L=t[s.i:s.j].split('\n'); s.de={}; s.us={}; s.lab=['entry']; s.of=[]
        for l in L:
            m=re.match(r'([\w.]+):',l)
            if m: s.lab.append(m[1])
            s.of.append(len(s.lab)-1)
        s.ix={n:k for k,n in enumerate(s.lab)}; n=len(s.lab); succ=[[] for _ in range(n)]; s.term={}
        for k,l in enumerate(L):
            if l.startswith(('  br ','  ret','  switch','  unreachable')): s.term[s.of[k]]=k
            if 'label %' in l: succ[s.of[k]]+=[s.ix[x] for x in re.findall(r'label %([\w.]+)',l)]
            m=re.match(r'  (%[\w.]+) = (.*)',l); b=(m[2] if m else l).split('  ;')[0]
            if m: s.de[m[1]]=(k,b)
            if ' = phi' in l:
                for v,p in re.findall(r'\[ (%[\w.]+), %([\w.]+) \]',l): s.us.setdefault(v,[]).append((None,k,p))
            else:
                for x in set(VAR.findall(b)): s.us.setdefault(x,[]).append((k,k,None))
        for v in s.us: s.us[v]=sorted((s.term[s.ix[p]] if a is None else a,u,p) for a,u,p in s.us[v] )if all(p is None or True for _,_,p in s.us[v]) else s.us[v]
        pred=[[] for _ in range(n)]
        for a,S in enumerate(succ):
            for b in S: pred[b].append(a)
        seen={0}; o=[]; st=[(0,iter(succ[0]))]
        while st:
            a,it=st[-1]
            for b in it:
                if b not in seen: seen.add(b); st.append((b,iter(succ[b]))); break
            else: o.append(a); st.pop()
        rp=o[::-1]; num={a:k for k,a in enumerate(rp)}; d={0:0}; ch=True
        while ch:
            ch=False
            for a in rp[1:]:
                q=None
                for p in pred[a]:
                    if p in d:
                        if q is None: q=p
                        else:
                            x,y=p,q
                            while x!=y:
                                while num[x]>num[y]: x=d[x]
                                while num[y]>num[x]: y=d[y]
                            q=x
                if d.get(a)!=q: d[a]=q; ch=True
        s.d=d; s.num=num
    def doms(s,a,b):
        while b!=a and b!=0: b=s.d[b]
        return a==b
    def common(s,x,y):
        while x!=y:
            while s.num[x]>s.num[y]: x=s.d[x]
            while s.num[y]>s.num[x]: y=s.d[y]
        return x
INT=re.compile(r'(add|sub|mul|and|or|xor|shl|lshr|ashr) i32 |bitcast |call i32 @dx\.op\.(binary|tertiary)\.i32')
FLT=re.compile(r'(fsub|fadd|fmul) fast float |(fsub|fadd|fmul) float ')
def remake(t,gap=6000,kind='both',log=None):
    P=Prog(t); L=P.L; n=0; ins={}; ren={}; got=[]
    # a scalar the nought is made of: one word of a constant block, read again as late as possible
    S=[v for v,(k,b) in P.de.items() if re.match(r'extractvalue %dx\.types\.CBufRet\.i32',b) and P.of[k]==0]
    base=max(S,key=lambda v:P.us[v][-1][0] if v in P.us else 0)
    last={v:u[-1][0] for v,u in P.us.items()}; far={}
    for v,(k,b) in P.de.items():
        i=INT.match(b); f=FLT.match(b)
        if not((i and kind!='float') or (f and kind!='int')) or v not in P.us: continue
        U=P.us[v]; before=k; cut=None
        for q,(a,u,p) in enumerate(U):
            if a>=before+gap: cut=q; bf=before
            before=max(before,a)
        if cut is None: continue
        fu=U[cut:]; to=P.of[fu[0][0]]
        for a,u,p in fu[1:]: to=P.common(to,P.of[a])
        st=next(x for x in range(len(L)) if P.of[x]==to)
        if to==0 or st<bf+gap: continue
        far[v]=(to,st,fu,b)
    # keep those whose operands are held to there anyway, or are made again too
    ok=dict(far); ch=True
    while ch:
        ch=False
        for v,(to,st,fu,b) in list(ok.items()):
            for x in set(VAR.findall(b)):
                if x in ok and P.doms(ok[x][0],to): continue
                if x in P.de and last.get(x,0)>st and not(x in far and x not in ok and False): continue
                if x not in P.de: continue
                del ok[v]; ch=True; break
    byb={}
    for v,(to,st,fu,b) in ok.items(): byb.setdefault(to,[]).append(v)
    for to,V in sorted(byb.items(),key=lambda e:P.num[e[0]]):
        a=next(x for x in range(len(L)) if P.of[x]==to and not re.match(r'[\w.]+:|\s*$|  %\S+ = phi',L[x])); o=ins.setdefault(a,[]); z=f'%z.{to}'
        o+=[f'  {z}a = add i32 {base}, 1',f'  {z}b = mul i32 {z}a, {base}',f'  {z}z = and i32 {z}b, 1']
        V.sort(key=lambda v:P.de[v][0]); 
        for v in V:
            b=ok[v][3]; leaf=False
            for x in set(VAR.findall(b)):
                if x in ok and P.doms(ok[x][0],to): b=re.sub(re.escape(x)+r'(?![\w.])','%m.'+x[1:],b)
                else: leaf=x
            if leaf:
                ty='float' if FLT.match(b) or b.startswith('bitcast float') else 'i32'; n+=1; h=f'%h.{n}'
                if ty=='i32': o.append(f'  {h} = add i32 {leaf}, {z}z')
                else: o+= [f'  {h}i = bitcast float {leaf} to i32',f'  {h}j = add i32 {h}i, {z}z',f'  {h} = bitcast i32 {h}j to float']
                b=re.sub(re.escape(leaf)+r'(?![\w.])',h,b)
            o.append(f'  %m.{v[1:]} = {b}'); got.append((v,ok[v][3][:70]))
            for at,u,p in ok[v][2]: ren.setdefault(u,[]).append((v,p))
    R=[]
    for k,l in enumerate(L):
        if k in ins: R+=ins[k]
        for v,p in ren.get(k,[]):
            if p is None: l=re.sub(re.escape(v)+r'(?![\w.])','%m.'+v[1:],l)
            else: l=re.sub(r'\[ '+re.escape(v)+r', %'+re.escape(p)+r' \]',f'[ %m.{v[1:]}, %{p} ]',l)
        R.append(l)
    return t[:P.i]+'\n'.join(R)+t[P.j:],got
if __name__=='__main__':
    import dxasm,regs,one_row
    t=one_row.names(open(sys.argv[1],encoding='utf-8',errors='replace').read().replace('\r','')); g=int(sys.argv[3]) if len(sys.argv)>3 else 6000; k=sys.argv[4] if len(sys.argv)>4 else 'both'
    if 'row' in sys.argv: t,f=one_row.change(t); print(f)
    t,got=remake(t,g,k); print(len(got),'made again:',got[:60]); f=sys.argv[2]; open(f.replace('.dxil','.ll'),'w').write(t); open(f,'wb').write(dxasm.sign(dxasm.assemble(t))); r=regs.compile(f,keep=True); print(k,g,{q:r.get(q) for q in('wave','v','s','scr','isa','threads','why') if q in r})
