"""12/27: what named functions of the title cost here: own time and with all they call, ms a frame. usage: title_these.py <pack> <fps> <rva hex,...> [top n: the title's dearest functions by own time]"""
import sys,pickle,re,struct,bisect,collections as C
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; fps=float(sys.argv[2]); ask=[int(x,16) for x in sys.argv[3].split(',')]; top=int(sys.argv[4]) if len(sys.argv)>4 else 0
b=open('@WORK@/GTA6/PrivateBuildV6/cache/images/larp-image-b99f876b74d4a77f.dll','rb').read(); pe=struct.unpack_from('<I',b,60)[0]; n=struct.unpack_from('<H',b,pe+6)[0]; o=struct.unpack_from('<H',b,pe+20)[0]
S=[struct.unpack_from('<IIII',b,pe+24+o+40*i+8) for i in range(n)]; ex,sz=struct.unpack_from('<II',b,pe+24+112+24); at=lambda r:next(p+r-v for vs,v,rs,p in S if v<=r<v+max(vs,rs)); q=at(ex); P={}
rows=[struct.unpack_from('<III',b,q+i) for i in range(0,sz,12)]; start=[r[0] for r in rows if r[1]]; own={}
for s,e,u in rows:
    if not e: continue
    k=s
    for _ in range(9):
        x=at(u&~1); fl=b[x]>>3
        if not fl&4: break
        c=(b[x+2]+1)//2*4+4; k,_,u=struct.unpack_from('<III',b,x+c)
    own[s]=k
base=C.Counter()
for v in st.values():
    for a,c in zip(v,v[1:]):
        if 'job_wait::worker_look' in F[a] and '!0x' in F[c]: base[int(F[c].split('!')[1],16)-0x221c261]+=1
import os,titlebase; base=base.most_common(1)[0][0] if base else titlebase.base(); end=base+0x7800000; fn={}
for i,f in enumerate(F):
    m=re.match(r'^"?Unknown"?!0x([0-9a-f]+)$',f)
    if m and base<=int(m[1],16)<end: r=int(m[1],16)-base; j=bisect.bisect_right(start,r)-1; fn[i]=own.get(start[j],start[j]) if j>=0 else r
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; per=1/span/fps; a,z=C.Counter(),C.Counter()
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    if v[0] in fn: a[fn[v[0]]]+=1
    for x in {fn[x] for x in v if x in fn}: z[x]+=1
print('base %x, %.1f s, samples %d = %.0f ms a frame'%(base,span,len(D['sm']),len(D['sm'])*per))
for r in ask: print('%8x  own %6.2f  with all it calls %6.2f ms a frame'%(r,a[r]*per,z[r]*per))
for r,c in a.most_common(top): print('  %8x own %6.2f all %6.2f'%(r,c*per,z[r]*per))
