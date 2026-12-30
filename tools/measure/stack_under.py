"""CPU of one process under a frame (substring), from an `xperf -a dumper -symbols` text: leaf functions, threads, and the callers. (12/24)
usage: py -3.11 -I stack_under.py <dump> <proc.exe> <secs> <substring>"""
import sys,collections as C
p,proc,secs,want=sys.argv[1],sys.argv[2].lower(),float(sys.argv[3]),sys.argv[4]
leaf=C.Counter(); up=C.Counter(); th=C.Counter(); mid=C.Counter(); cur=None; st=[]; n=0
def flush():
    global n
    if not cur or not st: return
    i=[k for k,f in enumerate(st) if (want in f if want!='KERNEL' else 'ntoskrnl' not in f and '.sys' not in f)]
    if not i: return
    i=i[0]; n+=1; leaf[st[0]]+=1; th[cur]+=1; up[' <- '.join(f.split('!',1)[-1] if 'larp-image' in f else f for f in st[i:i+7])]+=1; mid[' > '.join(reversed([f for f in st[max(0,i-7):i]]))]+=1
ts=None
for l in open(p,encoding='utf-8',errors='replace'):
    s=l.lstrip()
    if s.startswith('SampledProfile,'):
        flush(); st=[]; q=[x.strip() for x in s.split(',')]; cur=q[3] if len(q)>3 and proc+' (' in q[2].lower() else None; ts=q[1] if len(q)>1 else None
        if cur and want=='KERNEL' and not q[4].lower().startswith('0xffff'): cur=None
    elif cur and s.startswith('Stack,'):   # only the sample's own stack: waits and wake-ups have stacks too
        q=s.split(',',5)
        if q[1].strip()==ts and q[2].strip()==cur: st.append(q[5].strip())
flush(); f=100/1000/secs
print('%.1f %% of a core'%(n*f)); 
for t,c,k in (('leaf',leaf,16),('below',mid,10),('above',up,8),('threads',th,12)): print(t); [print('  %6.1f  %s'%(v*f,x[:420])) for x,v in c.most_common(k)]
