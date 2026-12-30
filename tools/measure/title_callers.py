"""The title's code that leads to one of our functions (12/25): return addresses as rvas, innermost first. usage: title_callers.py <pack> <regex of ours> [depth=5] [rows=25]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); F,st=D['F'],D['st']; W=re.compile(sys.argv[2]); dep=int(sys.argv[3]) if len(sys.argv)>3 else 5; rows=int(sys.argv[4]) if len(sys.argv)>4 else 25
base=None
for v in st.values():
    for a,b in zip(v,v[1:]):
        if 'job_wait::worker_look' in F[a] and '!0x' in F[b]: base=int(F[b].split('!')[1],16)-0x221c261; break
    if base: break
base=base or 0x7fffa5710000   # (12/25; the same until the PC restarts)
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6
B=[re.sub(r'<.*','',f.replace('larp-134-v6.exe!','')) for f in F]; L={i for i,b in enumerate(B) if W.search(b)}
def n(x):
    f=F[x]; m=re.search(r'^"?Unknown"?!0x([0-9a-f]+)$',f)
    return '%x'%(int(m[1],16)-base) if m else B[x][-34:]
C=Co.Counter()
for k in D['sm']:
    v=st.get(k)
    if not v: continue
    h=[i for i,x in enumerate(v) if x in L]
    if h: C[' < '.join(n(x) for x in v[h[-1]+1:h[-1]+1+dep])]+=1
print('base %x'%base)
for a,c in C.most_common(rows): print('%7.1f %s'%(c/span,a))
