"""What all threads of the game did in a time window of a trace, beside a quiet one (12/26): CPU by thread, own functions, and sleeps by stack.
usage: window_cpu.py <pack.pkl> <from s> <to s> [thread name part]"""
import sys,pickle,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); A,B=float(sys.argv[2])*1e6,float(sys.argv[3])*1e6; only=sys.argv[4] if len(sys.argv)>4 else None
F,st,N=D['F'],D['st'],D['names']
def short(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-60:]
# running time a thread (switches), samples a function
on={}; run=C.Counter(); off={}; slept=C.Counter()
for t,new,old,cpu,why in D['cs']:
    if t<A-2e5 or t>B: continue
    if old in on: run[old]+=max(0,t-max(A,on.pop(old)))
    on[new]=t
    if new in off:
        a,w=off.pop(new)
        if t>A and w=='Waiting':
            s=st.get((t,new))
            if s: slept[(N.get(new,'?'),' < '.join(short(F[i]) for i in s if not re.search('ntoskrnl|ntdll|KERNELBASE|^std',F[i]))[:200])]+=t-max(A,a)
    off[old]=(t,why)
ms=(B-A)/1e3
print(f'window {ms:.0f} ms; game threads busy {sum(v for k,v in run.items() if k in N)/1e3/ms:.1f} cores')
by=C.Counter()
for k,v in run.items():
    if k in N: by[re.sub(r'\d+$','#',N[k] or '?')]+=v
for k,v in by.most_common(22): print(f'  {v/1e3/ms:5.2f} cores {k}')
own=C.Counter(); inc=C.Counter(); n=0
for t,x in D['sm']:
    if A<=t<=B and x in N and (not only or only in (N[x] or '')):
        s=st.get((t,x)) or (); n+=1
        if s: own[short(F[s[0]])]+=1
        for f in {short(F[i]) for i in s if F[i].startswith('larp-134') or 'd3d' in F[i].lower() or 'amd' in F[i].lower()}: inc[f]+=1
print(n,'samples; own:'); [print(f'  {v:5d} {k}') for k,v in own.most_common(25)]
print('with all they call:'); [print(f'  {v:5d} {k}') for k,v in inc.most_common(45)]
if only: print('sleeps, ms:'); [print(f'  {v/1e3:7.1f} {k}') for k,v in slept.most_common(300) if only in (k[0] or '')][:12]
