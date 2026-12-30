"""CPU spent inside the graphics driver and D3D12, by the function of ours (or the title's) that called, from a stack dump. (12/24)
usage: py -3.11 -I driver_split.py <dump> <fps> <rows> <module prefixes>"""
import sys,re,collections as C
p,fps,rows=sys.argv[1],float(sys.argv[2]),int(sys.argv[3]) if len(sys.argv)>3 else 30
D=tuple(sys.argv[4].split(',')); by=C.Counter(); two=C.Counter(); no=C.Counter(); cur=None; st=[]; t0=t1=None
def flush():
    if not cur or not st or not st[0].startswith(D): return
    i=next((k for k,f in enumerate(st) if not f.startswith(D)),None)
    if i is None: no[st[-1]]+=1; by['(no caller: driver thread or lost stack)']+=1; return
    f=[(re.sub(r'^larp-134-v6.exe!','',x) if 'larp-image' not in x else 'title %x'%(int(x.split('!0x')[1],16)-0x7fffba320000)) for x in st[i:i+4]]; f=[x for x in f]
    j=next((k for k,x in enumerate(f) if 'windows::' not in x),0)
    by[' <- '.join(x[:90] for x in f[:j+3])]+=1
for l in open(p,encoding='utf-8',errors='replace'):
    s=l.lstrip()
    if s.startswith('SampledProfile,'):
        flush(); st=[]; q=[x.strip() for x in s.split(',')]
        if q[1].isdigit(): t1=int(q[1]); t0=t0 or t1
        ts=q[1]; cur=q[3] if 'larp-134-v6' in q[2] else None
    elif cur and s.startswith('Stack,'):
        q=s.split(',',5)
        if q[1].strip()==ts and q[2].strip()==cur: st.append(q[5].strip())
flush(); f=1000/((t1-t0)/1e6*fps)/1000   # one sample = 1 ms
n=sum(by.values()); print(sys.argv[4],'%.1f ms a frame (1 ms samples)'%(n*f))
for k,v in by.most_common(rows): print('%6.2f  %s'%(v*f,k))
print(no.most_common(4))
