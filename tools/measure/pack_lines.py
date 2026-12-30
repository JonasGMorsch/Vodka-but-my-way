"""Hot source lines inside functions of ours, from a pack (12/26). usage: pack_lines.py <pack.pkl> <exe with pdb beside> <A s> <B s> <fps> <rows> <function part> [more parts]
Finds the image's base itself (samples of one function must lie in one entry of .pdata). A line = outermost inlined frame of our crates > innermost."""
import sys,pickle,struct,bisect,re,subprocess,collections as C
pk,exe,A,B,fps,rows=sys.argv[1],sys.argv[2],float(sys.argv[3])*1e6,float(sys.argv[4])*1e6,float(sys.argv[5]),int(sys.argv[6]); want=sys.argv[7:]
D=pickle.load(open(pk,'rb')); F,st,ip,sm=D['F'],D['st'],D['ip'],D['sm']; n=(B-A)/1e6*fps
f=open(exe,'rb'); d=f.read(4096); pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; so=struct.unpack_from('<H',d,pe+20)[0]
size=struct.unpack_from('<I',d,pe+24+56)[0]; pr,ps=struct.unpack_from('<II',d,pe+24+112+24); sec=[struct.unpack_from('<8sIIII',d,pe+24+so+40*i) for i in range(ns)]
o=next(pr-s[2]+s[4] for s in sec if s[2]<=pr<s[2]+max(s[1],s[3])); f.seek(o); t=f.read(ps); R=sorted(struct.unpack_from('<II',t,i) for i in range(0,ps-11,12)); S0=[r[0] for r in R]
ours=C.defaultdict(list)
for i,k in enumerate(sm):
    s=st.get(k)
    if s and F[s[0]].startswith('larp-134-v6.exe!'): ours[F[s[0]]].append(int(ip[i],16))
lo,hi=min(min(v) for v in ours.values()),max(max(v) for v in ours.values()); big=[v for v in sorted(ours.values(),key=len,reverse=True)[:60]]
def score(b):
    z=0
    for v in big:
        e={bisect.bisect_right(S0,a-b) for a in v[:40]}; j=v[0]-b; q=bisect.bisect_right(S0,j)-1
        z+=len(e)==1 and 0<=q<len(R) and R[q][0]<=j<R[q][1]
    return z
base=max(range((hi-size)&~0xffff,(lo&~0xffff)+1,0x10000),key=score); print(f'base {base:x}, {score(base)} of {len(big)} functions fit')
for w in want:
    L=C.Counter()
    for i,k in enumerate(sm):
        if A<=k[0]<B:
            s=st.get(k)
            if s and w in F[s[0]] and F[s[0]].startswith('larp-134'): L[int(ip[i],16)-base]+=1
    K=list(L); r=subprocess.run(['C:/Program Files/LLVM/bin/llvm-symbolizer.exe','--obj='+exe,'--relative-address','--functions=short'],input='\n'.join(hex(a) for a in K),capture_output=True,text=True,encoding='utf-8',errors='replace').stdout.replace('\r','').strip().split('\n\n')
    G=C.Counter(); G2=C.Counter()
    for a,x in zip(K,r):
        l=x.split('\n'); fr=[(l[j],re.sub(r'.*[\\/]','',re.sub(r':\d+$','',l[j+1]))) for j in range(0,len(l)-1,2)]
        mine=[y for y in fr if re.search(r'^(?!mod\.rs|core).*',y[1])]; out=fr[-1]; inn=fr[0]
        rs=[y for y in fr if y[1].split(':')[0] in('recorder.rs','space.rs','views.rs','rootsig.rs','engine.rs','fast.rs','title.rs','layouts.rs','cached.rs','buffers.rs','records.rs','programs.rs','kept.rs')]
        G[(' < '.join(f'{y[1]}' for y in rs[::-1][:4][::-1]))]+=L[a]; G2[out[1]+' '+re.sub('<.*','',inn[0])[-40:]]+=L[a]
    tot=sum(L.values()); print(f'\n{w}: {tot/n:.2f} ms a frame'); [print(f'{c/n:6.2f}  {k}') for k,c in G.most_common(rows)]
