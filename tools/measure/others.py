# CPU time by process in a kernel trace, ms a frame and threads at once. usage: others.py <etl> <fps> [from us] [to us]
import sys,subprocess,collections as C,re
X='C:/Program Files (x86)/Windows Kits/10/Windows Performance Toolkit/xperf.exe'; a,b=(sys.argv[3:5] or ('4000000','9000000')); fps=float(sys.argv[2])
p=subprocess.Popen([X,'-i',sys.argv[1],'-a','dumper','-range',a,b],stdout=subprocess.PIPE,text=True,errors='replace'); on={}; T=C.Counter(); th=C.Counter(); lo=hi=None
for l in p.stdout:
    if not l.lstrip().startswith('CSwitch,'): continue
    f=[x.strip() for x in l.split(',')]
    if not f[1].isdigit(): continue
    t=int(f[1]); c=int(f[16]); lo=lo or t; hi=t
    if c in on: n,x,s=on[c]; T[n]+=t-s; th[(n,x)]+=t-s
    on[c]=(f[2],f[3],t)
d=hi-lo; fr=d/1e6*fps
for n,v in T.most_common(18):
    if n.startswith('Idle'): continue
    print('%5.2f threads at once, %6.2f ms a frame  %s   %s'%(v/d,v/1000/fr,n,[(x,round(w/d,2)) for (m,x),w in th.most_common(4000) if m==n][:4]))
