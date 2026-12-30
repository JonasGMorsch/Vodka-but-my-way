"""Threads asleep until the card's driver has memory for them (12/26): MakeResident and the driver's own waits, by our function that asked.
usage: card_waits.py <pack> [from s] [to s]   ms in all, times, the longest; then the longest ones"""
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st,cs,N=D['F'],D['st'],D['cs'],D['names']
A=float(sys.argv[2])*1e6 if len(sys.argv)>2 else 0; B=float(sys.argv[3])*1e6 if len(sys.argv)>3 else 1e18
def s(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-70:]
W=[bool(re.search(r'PagingOperation::Wait|WaitForSynchronizationObjectFromCpuCB|MakeResident_Worker|AllocateCB|CreateAllocation',f)) for f in F]; O=[bool(re.search(r'hustler_pc|larp_|vodka',f)) for f in F]
off={}; T=C.defaultdict(list)
for c in cs:
    t,new,old=c[:3]
    if new in off:
        a=off.pop(new)
        v=st.get((t,new))
        if v and A<=a<=B and any(W[x] for x in v):
            api=next((s(F[x]) for x in reversed(v) if re.match(r'(D3D12Core|d3d12)',F[x],re.I)),'')
            T[' < '.join([s(F[x]).split('::',1)[-1] for x in v if O[x]][:4])+'  ['+api.split('!')[-1][-40:]+']'].append(((t-a)/1e3,a/1e6,new))
    off[old]=t
for k,v in sorted(T.items(),key=lambda x:-sum(y[0] for y in x[1]))[:22]: print('%8.1f ms %6d  longest %6.1f at %.3f  %s'%(sum(x[0] for x in v),len(v),*max(v)[:2],k))
