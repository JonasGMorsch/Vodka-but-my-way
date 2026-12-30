"""Every sleep of one thread in a window, with its whole own stack and who woke it (12/26). usage: sleeps_of.py <pack.pkl> <tid> <A s> <B s> [least ms=0.3] [frames=14]"""
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); tid=int(sys.argv[2]); A,B=float(sys.argv[3])*1e6,float(sys.argv[4])*1e6; least=float(sys.argv[5]) if len(sys.argv)>5 else .3; n=int(sys.argv[6]) if len(sys.argv)>6 else 14
F,st,N=D['F'],D['st'],D['names']; off=None; by=C.Counter(); cnt=C.Counter(); rd=[r for r in D['rd'] if r[2]==tid and A-1e5<=r[0]<=B]
def short(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return re.sub(r'^(hustler_pc|vodka|larp_\w+)::(render::)?','',f)[-52:]
ran=0; on=None
for t,new,old,cpu,why in D['cs']:
    if t<A-1e5 or t>B: continue
    if old==tid:
        off=(t,why)
        if on: ran+=t-max(on,A) if t>A else 0
    if new==tid:
        on=t
        if off and t>A:
            d=(t-max(off[0],A))/1e3; s=[short(F[i]) for i in st.get((t,tid)) or []]; s=[f for f in s if not re.search('^ntoskrnl.exe!(Ki|Kx|Ke|Sw)|^KernelBase|Unknown',f)]
            k=' < '.join(s[:n]); w=[r for r in rd if off[0]<=r[0]<=t+5]; by[(off[1],k)]+=d; cnt[(off[1],k)]+=1
            if d>=least: print(f'{off[0]/1e6:.4f} +{d:5.1f} {off[1]:8s} woken by {(N.get(w[-1][1]) or w[-1][1]) if w else "?"}: {k}')
print(f'ran {ran/1e3:.1f} of {(B-A)/1e3:.1f} ms'); print('--- by place, ms, times'); [print(f'  {v:6.1f} {cnt[k]:4d} {k}') for k,v in by.most_common(10)]
