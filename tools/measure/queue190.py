import re
for run in ['189','190']:
    txt=open(r'@WORK@\victory-cache\logs\run%s.err'%run,encoding='utf-8',errors='replace').read()
    txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
    qs=[]
    for l in txt.splitlines():
        if 'textures picked by index, the queue' in l:
            m=re.search(r'queue: (\d+) slots, (\d+) of them due.*?\(the oldest written (\d+) frames ago\), (\d+) waiting',l)
            if m: qs.append(tuple(map(int,m.groups())))
    n=len(qs)
    print(run,'n=',n)
    for name,qq in [('early',qs[:n//3]),('mid',qs[n//3:2*n//3]),('late',qs[2*n//3:])]:
        if qq: print('  ',name,'maxslots',max(q[0] for q in qq),'maxwait',max(q[3] for q in qq),'maxoldest',max(q[2] for q in qq))
