"""12/27: a function of the title with the samples on each instruction. usage: title_hot.py <pack> <fps> <rva> [least % shown with context=0 all]"""
import sys,pickle,re,subprocess,collections as C,titlebase,os
D=pickle.load(open(sys.argv[1],'rb')); fps=float(sys.argv[2]); F,st=D['F'],D['st']; base=titlebase.base(); span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; ipn={}
for i,f in enumerate(F):
    m=re.match(r'^"?Unknown"?!0x([0-9a-f]+)$',f)
    if m: ipn[i]=int(m[1],16)-base
c=C.Counter(); callers=C.defaultdict(C.Counter)
ends=[int(x,16) for x in sys.argv[3].split(',')]
for k in D['sm']:
    v=st.get(k)
    if v and v[0] in ipn: c[ipn[v[0]]]+=1; callers[ipn[v[0]]][next((ipn[x] for x in v[1:] if x in ipn),0)]+=1
here=os.path.dirname(os.path.abspath(__file__))
for r in ends:
    n=int(sys.argv[4]) if len(sys.argv)>4 else 600
    o=subprocess.run([sys.executable,here+'/tdis.py','%x'%r,str(n)],capture_output=True,text=True).stdout.splitlines(); A=[(int(m[1],16),l) for l in o if (m:=re.match(r'([0-9a-f]+): ',l))]
    tot=sum(c[a] for a,_ in A) or 1; w=C.Counter()
    for a,_ in A: w.update(callers[a])
    print('== %x: %d samples, %.2f ms a frame; called from'%(r,tot,tot/span/fps),' '.join('%x:%d%%'%(a,100*x/tot) for a,x in w.most_common(8)))
    for a,l in A: print('%5s %s'%('%.1f'%(100*c[a]/tot) if c[a] else '',l[:105]))
