"""Windows' own time by who asked for it, ms a frame, the tracing's own share apart (12/26). usage: kernel_time.py <pack> <fps> [rows]"""
import pickle,re,sys,bisect,collections as C
sys.path.insert(0,'@WORK@/victory-cache/scripts'); from titlebase import base; B=base()
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); F,st,N=D['F'],D['st'],D['names']; cs=D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*fps)
K=re.compile(r'^(ntoskrnl|win32k|dxg|hal|FLTMGR|Ntfs|stor|amdkmdag|WppRec|CI|tcpip|ndis|nvme)',re.I); TR=re.compile(r'Rtlp?x?(LookupFunctionEntry|Unwind|Walk|Virtual|LookupUser)|EtwpTrace|EtwpStack|KiDeliverApc|EtwpLog|EtwTrace|RtlWalkFrame|PerfInfo|EtwpEvent')
def nm(x):
    m=re.match(r'"Unknown"!0x0*([0-9a-f]+)',x)
    if m: r=int(m[1],16)-B; return 'title+%x'%(r&~0xfff) if 0<=r<0xc000000 else 'other'
    a=x.split('!',1); return a[0][:11]+'!'+re.sub(r'<.*','',a[1])[-58:]
W=C.Counter(); S=C.Counter(); T=C.Counter(); fam=lambda n:re.sub(r'[-_ #]*\d+$','',n or '?')
for k in D['sm']:
    v=st.get(k)
    if not v or not K.match(F[v[0]]): continue
    j=next((i for i,x in enumerate(v) if not K.match(F[x])),len(v)); ks=[F[x].split('!',1)[-1] for x in v[:j]]
    if any(TR.search(x) for x in ks): T['the tracing itself']+=1; continue
    T['the rest']+=1; sysc=next((x for x in reversed(ks) if x.startswith('Nt') or x.startswith('Ki')),ks[-1] if ks else '?')
    us=[nm(F[x]) for x in v[j:]]; us=[x for x in us if not re.match(r'(ntdll|KernelBase|kernel32|KERNEL|win32u)',x)][:2]
    W[(fam(N.get(k[1])),sysc[:34],' < '.join(us)[:120])]+=1; S[sysc[:40]]+=1
print({a:round(c*u,1) for a,c in T.items()}); print(', '.join('%s %.1f'%(a,c*u) for a,c in S.most_common(16)))
for (t,s,w),c in W.most_common(int(sys.argv[3]) if len(sys.argv)>3 else 44): print('%5.2f %-20s %-30s %s'%(c*u,t[:20],s,w))
