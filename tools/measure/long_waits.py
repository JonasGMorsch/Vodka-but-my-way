"""Single long waits on threads a frame can need (12/25): every sleep over N ms with a frame of ours in its stack, by the call it sleeps in and
our callers. Idle waits for work are left out. usage: long_waits.py <min ms> <pack> [...]"""
import sys,pickle,re,collections as Co
lo=float(sys.argv[1])
IDLE=re.compile(r'thin::start|submitahead::run|worker_look|wait_card|job_wait|dstorage::work|::relay|recv|sleep|apu|audio|haptics|gameinput|logging|start::closure|present_|beat')
for p in sys.argv[2:]:
    D=pickle.load(open(p,'rb')); F,N,st=D['F'],D['names'],D['st']; off={}; C=Co.defaultdict(list); t0=min(c[0] for c in D['cs'])
    def cl(f):
        f=f.replace('larp-134-v6.exe!',''); q=None
        while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
        return re.sub(r'(larp_gpu|larp_hle::modules)::','',f)[-46:]
    c=[cl(f) for f in F]; o=[f.startswith('larp-134') and not re.match(r'(std|core|alloc|parking|larp_core::sync)',x) for f,x in zip(F,c)]; dv=[f.startswith(('D3D12','amdxc','DXGI','dxgi')) for f in F]
    for t,new,old,cpu,why in D['cs']:
        if old in N or old: off[old]=t
        if new in off:
            d=(t-off.pop(new))/1e3
            if d<lo or new not in N: continue
            v=st.get((t,new)); 
            if not v: continue
            ours=[c[i] for i in v if o[i]]
            if not ours or any(IDLE.search(x) for x in ours[:3]): continue
            drv=[c[i] for i in v if dv[i]]
            C[' < '.join(ours[:4]),(drv[1] if len(drv)>1 else drv[0]) if drv else ''].append((round(d,1),round((t-t0)/1e6,2),N[new] if N[new] not in('?','Unknown','') else 'game'))
    print('==',p.split('/')[-1],'sleeps over %g ms: %d'%(lo,sum(map(len,C.values()))))
    for k,v in sorted(C.items(),key=lambda x:-sum(z[0] for z in x[1]))[:22]:
        print('  %3d x, longest %s | %s | %s | %s'%(len(v),sorted((z[0] for z in v),reverse=True)[:5],k[0],k[1],dict(Co.Counter(re.sub(r'[-_]?\d+$','',z[2]) for z in v))))
