# 12/27: the hottest addresses in one of the title's functions, with its code. usage: hot_in.py <pkl> <fps> <first rva> <last rva> [from s] [to s]
import pickle,sys,re,collections as C
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); a,z=int(sys.argv[3],16),int(sys.argv[4],16); A,B=2e6,15e6; F,st=D['F'],D['st']; t0=min(c[0] for c in D['cs']); h=C.Counter(); n=(B-A)/1e6*fps
rv={}
for i,q in enumerate(F):
    m=re.search(r'0x([0-9a-f]+)"?$',q)
    if m: rv[i]=int(m[1],16)-0x7fff96fd0000
tot=0
for k in D['sm']:
    if not A<=k[0]-t0<B: continue
    v=st.get(k)
    if not v: continue
    r=rv.get(v[0])
    if r is not None and a<=r<z: h[r]+=1; tot+=1
print('%.2f ms a frame, %d samples'%(tot/n,tot)); import subprocess
t=subprocess.run([sys.executable,'@WORK@/victory-cache/scripts/tdis.py','%x'%a,'%#x'%(z-a)],capture_output=True,text=True).stdout
for l in t.splitlines()[1:]:
    x=int(l.split(':',1)[0],16); print('%7s %s'%('%.2f%%'%(100*h[x]/tot) if h[x] else '',l))
