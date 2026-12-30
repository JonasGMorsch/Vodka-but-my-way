"""CPU ms a frame by function of our exe (named) and by module, with RAM trips beside it, from prof_at_flight + miss_at_flight dumps (12/24).
usage: py -3.11 -I top_fn.py <vodka.exe with pdb> <fps> <prof.txt> [miss.txt] [rows=70]"""
import sys,re,subprocess,collections as C
if __name__=="__main__": exe,fps,prof=sys.argv[1],float(sys.argv[2]),sys.argv[3]; miss=sys.argv[4] if len(sys.argv)>4 else None; rows=int(sys.argv[5]) if len(sys.argv)>5 else 70
P='larp-134-v6.exe ('
def load(p,ev):
    A=C.Counter(); M=C.Counter(); T=C.Counter(); base=None; t0=t1=0
    for l in open(p,errors='replace'):
        k=l[:40]
        if ev in k:
            q=l.split(',',8)
            if not q[1].strip().isdigit(): continue
            t1=int(q[1]); t0=t0 or t1
            if P not in q[2]: continue
            a=int(q[4],16); m=(q[7] if len(q)>7 else '?').strip().split('!')[0].strip('"'); M[m]+=1; A[a]+=(m=='larp-134-v6.exe'); T[(m,q[3].strip())]+=1
        elif base is None and ('ImageId' in k or 'I-DC' in k) and 'larp-134-v6.exe"' in l: base=int(re.search(r'\),\s*(0x[0-9a-f]+)',l)[1],16)
    return {a:c for a,c in A.items() if c},M,base,(t1-t0)/1e6
def names(rvas,exe=None):
    exe=exe or globals()["exe"]
    r=subprocess.run(['C:/Program Files/LLVM/bin/llvm-symbolizer.exe','--obj='+exe,'--relative-address','--functions=linkage','--no-inlines','--demangle'],input='\n'.join(hex(x) for x in rvas),capture_output=True,text=True,encoding='utf-8',errors='replace').stdout
    return [b.split('\n')[0] for b in r.split('\n\n')][:len(rvas)]
def short(n):
    n=re.sub(r'<[^<>]*>','',re.sub(r'<[^<>]*>','',re.sub(r'<[^<>]*>','',n))); n=re.sub(r'\(.*','',n); return n[-62:]
def by(p,ev):
    A,M,base,s=load(p,ev); K=list(A); N=names([a-base for a in K]); F=C.Counter()
    for a,n in zip(K,N): F[short(n)]+=A[a]
    return F,M,s
if __name__=='__main__':
    F,M,s=by(prof,'SampledProfile'); w=.25/(s*fps); print('%.0f s; whole game %.1f ms a frame'%(s,sum(M.values())*w)); [print('%7.2f %s'%(n*w,m)) for m,n in M.most_common(14)]
    G=C.Counter(); q=1
    if miss: G,MM,s2=by(miss,'PmcInterrupt'); q=sum(MM.values())/100
    print('ms a frame, share of all RAM trips, our function'); cum=0
    for f,n in F.most_common(rows): cum+=n*w; print('%6.2f %5.2f%% %s'%(n*w,G[f]/q,f))
    print('listed %.1f of %.1f'%(cum,sum(F.values())*w))
