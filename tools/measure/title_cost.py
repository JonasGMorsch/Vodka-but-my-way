"""The title's own time by function (12/25), ms a second of trace, self and inclusive. usage: title_cost.py <title image> <pack> <most> [rva ...]"""
import sys
src=open('@WORK@/victory-cache/scripts/long_frames.py',encoding='utf-8').read()
A=sys.argv; exec(src.split("SYS=(")[0].replace("LONG=sys.argv[1],float(sys.argv[2])*1e3","LONG=sys.argv[1],0"))
D=pickle.load(open(A[2],'rb')); F,st,N=D['F'],D['st'],D['names']; base=None
for v in st.values():
    for a,b in zip(v,v[1:]):
        if 'job_wait::worker_look' in F[a] and '!0x' in F[b]: base=int(F[b].split('!')[1],16)-0x221c261; break
    if base: break
base=base or 0x7fffc6300000   # (the same until the PC restarts)
nm=[]
for f in F:
    m=re.search(r'!0x([0-9a-f]+)$',f); a=int(m[1],16)-base if m else -1
    nm.append('%x'%root(a) if 0<=a<size else None)
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; own,inc=Co.Counter(),Co.Counter()
for k in D['sm']:
    v=st.get(k) or ()
    if v and nm[v[0]]: own[nm[v[0]]]+=1
    for f in {nm[x] for x in v if nm[x]}: inc[f]+=1
print('base %x, title self %.0f ms a second (about /37 for a frame)'%(base,sum(own.values())/span))
print('asked for:',{r:'%.1f self, %.1f incl'%(own[r]/span,inc[r]/span) for r in A[4:]})
for f,c in own.most_common(int(A[3])): print('  %-9s %6.1f self %7.1f incl'%(f,c/span,inc[f]/span))
