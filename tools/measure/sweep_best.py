"""12/26: what the sweep found, against the old pack and against what the translator makes now. sweep_best.py <census.json> <new.json> <sweep dir>"""
import sys,json,re,os,hashlib; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
A=json.load(open(sys.argv[1])); N=json.load(open(sys.argv[2])); O=sys.argv[3]; D=json.load(open(O+'/done.json')); T={}
for p in sorted(os.listdir(O)):
    if p.endswith('.pack'):
        f,R=regs.rows(O+'/'+p)
        for k,r in R.items():
            if k[1]==3: T.setdefault('%016x'%k[0],{}).setdefault(hashlib.md5(regs.code(f,r)).hexdigest()[:12],[]).append(p[:-5])
tot=[0,0,0,0]; pick={}
for a in A:
    h=a['h']
    if h not in T: continue
    n=N.get(h,{}); now=n.get('threads',a.get('threads')); nv=(n.get('wave',a.get('wave')),n.get('v',a.get('v')))
    F=sorted(((D[h+m],t) for m,t in T[h].items() if 'v' in D.get(h+m,{}) and not D[h+m]['scr']),key=lambda r:(-r[0]['threads'],r[0]['isa']))
    if not F: continue
    b,t=F[0]; c=a.get('con'); ct=c and regs.fit(c[1],c[0])[1]
    tot[0]+=a['ms']; tot[1]+=a['ms']*a['threads']; tot[2]+=a['ms']*now; tot[3]+=a['ms']*max(now,b['threads'])
    if b['threads']>now: pick[h]=t[0]; print('%.3f %s old %d now %d (w%d v%d) best %d (w%d v%d) console %s  %s'%(a['ms'],h,a['threads'],now,*nv,b['threads'],b['wave'],b['v'],ct,' '.join(t[:6])))
print('%.2f ms; lanes at once by time: old %.0f, now %.0f, best %.0f'%(tot[0],*(x/tot[0] for x in tot[1:])),len(pick)); json.dump(pick,open(O+'/pick.json','w'),indent=0)
