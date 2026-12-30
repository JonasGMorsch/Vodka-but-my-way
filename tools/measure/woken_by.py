# whom threads with this in their sleeping stacks wake, and what those were asleep in. usage: woken_by.py <pkl> <fps> <regex> [from s] [to s]
import pickle,sys,re,collections as C,bisect
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); X=re.compile(sys.argv[3]); A,B=[float(x)*1e6 for x in (sys.argv[4:6] or ('5','12'))]; F,st,N=D['F'],D['st'],D['names']; n=(B-A)/1e6*fps
mark={i for i,f in enumerate(F) if X.search(f)}; own=C.Counter()
for (t,x),v in st.items():
    if A<=t<=B and any(i in mark for i in v): own[x]+=1
T={x for x,k in own.items() if k>20}; print('threads:',[(x,N.get(x),own[x]) for x in T])
sw=C.defaultdict(list)
for t,new,old,cpu,why in D['cs']:
    if A-2e5<=t<=B: sw[new].append((t,1)); sw[old].append((t,0))
ts={k:[e[0] for e in v] for k,v in sw.items()}
run=C.Counter(); W=C.Counter(); L=C.Counter(); ex={}
for r in D['rd']:
    if A<=r[0]<=B and r[1] in T:
        x=r[2]; i=bisect.bisect_left(ts.get(x,[]),r[0])-1
        if i<0 or sw[x][i][1]: continue
        off=sw[x][i][0]
        # the stack at switch-in is what it slept in
        j=i+1; s=st.get((ts[x][j],x)) if j<len(ts[x]) else None
        nm=' < '.join(F[k].replace('larp-134-v6.exe!','')[:46] for k in (s or ())[:9] if not re.search('ntoskrnl|toskrnl|ntdll|win32u',F[k]))[:190] if s else '?'
        W[(N.get(x,'?'),nm)]+=1; L[(N.get(x,'?'),nm)]+=r[0]-off
for t in T:
    v=sw[t]; run[t]=sum(b[0]-a[0] for a,b in zip(v,v[1:]) if a[1] and not b[1])/1000/n
print('they run, ms a frame:',{t:round(v,2) for t,v in run.items()})
for k,v in L.most_common(16): print('%5.1f a frame, asleep %6.2f ms a frame before: %s | %s'%(W[k]/n,v/1000/n,*k))
