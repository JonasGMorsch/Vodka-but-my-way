"""Hot instructions by function, quickly (12/25): samples are put to functions by the image's own table (.pdata), only those are named.
usage: hot_code.py <exe with pdb beside> <fps> <dump with SampledProfile lines> [name part] [spots] [before] [after]   (no name part: the list of functions)"""
import sys,re,subprocess,struct,bisect,collections as C
exe,fps,p=sys.argv[1],float(sys.argv[2]),sys.argv[3]; w=sys.argv[4] if len(sys.argv)>4 else ''; k,b,a=[int(x) for x in (sys.argv[5:8]+['12','40','12'][len(sys.argv[5:8]):])]
R=C.Counter(); base=None; t0=t1=None
for l in open(p,encoding='utf-8',errors='replace'):
    if 'SampledProfile' in l[:40]:
        q=l.split(',',7)
        if q[1].strip().isdigit():
            t1=int(q[1]); t0=t0 or t1
            if 'larp-134-v6.exe (' in q[2]: R[int(q[4],16)]+=1
    elif base is None and 'I-DC' in l[:40] and 'larp-134-v6.exe"' in l: base=int(re.search(r'\),\s*(0x[0-9a-f]+)',l)[1],16)
u=.25/((t1-t0)/1e6*fps); B='C:/Program Files/LLVM/bin/'; IB=0x140000000
d=open(exe,'rb').read(); pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; so=struct.unpack_from('<H',d,pe+20)[0]
sec=[struct.unpack_from('<8sIIII',d,pe+24+so+40*i) for i in range(ns)]; off=lambda r: next((r-q[2]+q[4] for q in sec if q[2]<=r<q[2]+max(q[1],q[3])),None)
pr,ps=struct.unpack_from('<II',d,pe+24+112+24); o=off(pr); Rf=sorted(x for x in struct.iter_unpack('<III',d[o:o+ps//12*12]) if x[0]); S0=[x[0] for x in Rf]
def root(r):
    i=bisect.bisect_right(S0,r)-1; g=Rf[i] if i>=0 and r<Rf[i][1] else None
    if not g: return r&~0xff
    for _ in range(8):
        x=off(g[2])
        if x is None or not d[x]>>3&4: break
        g=struct.unpack_from('<III',d,x+4+2*((d[x+2]+1)&~1))
    return g[0]
H=C.Counter(); at=C.defaultdict(C.Counter)
for x,n in R.items():
    r=x-base
    if 0<=r<0x6000000: f=root(r); H[f]+=n; at[f][r]+=n
top=[f for f,_ in H.most_common(3000)]
sy=lambda L,*o: subprocess.run([B+'llvm-symbolizer.exe','--obj='+exe,'--output-style=GNU',*o],input='\n'.join(hex(x+IB) for x in L),capture_output=True,text=True).stdout.split('\n')
n=sy(top,'--no-inlines','--functions=linkage','--demangle'); name={f:n[2*i] for i,f in enumerate(top) if 2*i<len(n)}
if not w:
    print('%.1f ms a frame in our exe'%(sum(H.values())*u)); [print('  %6.2f  %x  %s'%(H[f]*u,f,name.get(f,'?')[:110])) for f in top[:70]]; sys.exit()
for f in [f for f in top if w in name.get(f,'')][:2]:
    A=at[f]; print('== %s  %.2f ms a frame, %d places'%(name[f][:120],H[f]*u,len(A)))
    # by source line, all inlined callers kept in one string
    L=sorted(A); s=subprocess.run([B+'llvm-symbolizer.exe','--obj='+exe,'--inlines','--output-style=LLVM','--functions=short','--demangle'],input='\n'.join(hex(x+IB) for x in L),capture_output=True,text=True).stdout.strip().split('\n\n')
    ln=C.Counter(); fn=C.Counter()
    for x,t in zip(L,s):
        q=t.split('\n'); fr=[(q[i],re.sub(r'.*[\\/]','',q[i+1])) for i in range(0,len(q)-1,2)]
        own=[z for z in fr if 'draw.rs' in z[1] or 'larp' in z[1]] or fr
        ln[' < '.join('%s'%re.sub(r':\d+$','',z[1]) for z in fr[:3])]+=A[x]; fn[fr[0][0][-60:]]+=A[x]
    print(' by line'); [print('  %5.2f %s'%(c*u,z)) for z,c in ln.most_common(k*3)]
    print(' by inlined function'); [print('  %5.2f %s'%(c*u,z)) for z,c in fn.most_common(k)]
