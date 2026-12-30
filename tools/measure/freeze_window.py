"""Who touches video or system memory, and who sleeps on a lock, in a window of a trace (12/25). usage: freeze_window.py <pack> <from s> <to s>"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); A,B=float(sys.argv[2])*1e6,float(sys.argv[3])*1e6; F,N,st=D['F'],D['names'],D['st']
def s(f):
    p=None
    while p!=f: p=f; f=re.sub(r'<[^<>]*>','',f)
    return f.replace('larp-134-v6.exe!','')[-58:]
M=re.compile(r'VidMm|Paging|MapGpuVirtual|MakeResident|Evict|CreateCommittedResource|CreateHeap|CreatePlacedResource|DestroyAllocation|CreateAllocation|VirtualFree|VirtualAlloc|MiDecommit|MiDelete|NtFree|NtAllocate|TerminateDevice|Residency|Reclaim|Offer|Trim|MmUnmap|WorkingSet',re.I)
hit={i for i,f in enumerate(F) if M.search(f)}
off={}; W=Co.defaultdict(lambda:[0,0,0,0]); L=Co.defaultdict(lambda:[0,0,None])
for t,new,old,cpu,why in D['cs']:
    if old in N: off[old]=t
    if new in off:
        a=off.pop(new); d=min(t,B)-max(a,A)
        if d<=0: continue
        v=st.get((t,new),())
        h=[i for i in v if i in hit]
        if h:
            k=(N[new] or '?',' < '.join(s(F[i]) for i in v if not F[i].startswith('ntdll'))[:420]); e=W[k]; e[0]+=d; e[1]+=1; e[2]=max(e[2],d)
        if any(x in F[i] for i in v[:6] for x in('ERESOURCE','ExAcquire','KeAcquire','ExpAcquire','DxgkEngLock','PushLock','ExpWaitForResource','ExfAcquire')):
            k=(N[new] or '?',' < '.join(s(F[i]) for i in v)[:420]); e=L[k]; e[0]+=d; e[1]+=1
print('sleeps with memory calls on the stack'); [print('%7.1f ms in %3d, longest %.1f: %s | %s'%(e[0]/1e3,e[1],e[2]/1e3,k[0],k[1])) for k,e in sorted(W.items(),key=lambda x:-x[1][2])[:16]]
print('sleeps on kernel locks'); [print('%7.1f ms in %3d: %s | %s'%(e[0]/1e3,e[1],k[0],k[1])) for k,e in sorted(L.items(),key=lambda x:-x[1][0])[:10]]
S=Co.Counter(); n=0
for k in D['sm']:
    if A<=k[0]<=B:
        n+=1; v=st.get(tuple(k[:2]),()); h=[i for i in v if i in hit]
        if h: S[N.get(k[1]) or '?',' < '.join(s(F[i]) for i in v)[:330]]+=1
print('samples',n,'with memory calls',sum(S.values())); [print('%4d %s | %s'%(c,*k)) for k,c in S.most_common(12)]
