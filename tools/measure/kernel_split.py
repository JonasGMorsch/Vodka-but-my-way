"""CPU in the kernel by who asked: first frame of ours or the title's, with the Windows entry used. (12/24)
usage: py -3.11 -I kernel_split.py <dump> <fps> <rows>"""
import sys,re,collections as C
p,fps,rows=sys.argv[1],float(sys.argv[2]),int(sys.argv[3])
B=C.Counter(); E=C.defaultdict(C.Counter); cur=None; st=[]; t0=t1=None; n=0
K=('ntoskrnl','FLTMGR','Ntfs','dxgk','win32k','hal','stornvme','storport','dxgmms','amdkmdag','CI.','fltmgr','volsnap','partmgr','disk','CLASSPNP','volmgr','ntfs')
def flush():
    global n
    if not cur or not st or not st[0].startswith(K): return
    n+=1; i=next((k for k,f in enumerate(st) if not f.startswith(K)),None)
    if i is None: B['(interrupts and work with no user stack)']+=1; return
    j=next((k for k in range(i,len(st)) if st[k].startswith(('larp-134','larp-image'))),None)
    f=re.sub(r'^larp-134-v6.exe!','',st[j]) if j is not None else st[-1]
    if 'larp-image' in f: f='title %x'%(int(f.split('!0x')[1],16)-0x7fffba320000)
    if re.match(r'(std|core|alloc|windows)',f) and j is not None:
        g=next((re.sub(r'^larp-134-v6.exe!','',x) for x in st[j:] if re.match(r'larp-134-v6.exe!(larp|vodka)',x)),''); f=f[:50]+' <- '+g[:80]
    B[f[:150]]+=1; E[f[:150]][st[i].split('!')[0][:12]+st[i][-5:]]+=1
for l in open(p,encoding='utf-8',errors='replace'):
    s=l.lstrip()
    if s.startswith('SampledProfile,'):
        flush(); st=[]; q=[x.strip() for x in s.split(',')]
        if q[1].isdigit(): t1=int(q[1]); t0=t0 or t1
        ts=q[1]; cur=q[3] if 'larp-134-v6' in q[2] else None
    elif cur and s.startswith('Stack,'):
        q=s.split(',',5)
        if q[1].strip()==ts and q[2].strip()==cur: st.append(q[5].strip())
flush(); f=1/((t1-t0)/1e6*fps); print('kernel %.1f ms a frame'%(n*f))
for k,v in B.most_common(rows): print('%5.2f  %s   %s'%(v*f,k,' '.join('%s:%.2f'%(a,b*f) for a,b in E[k].most_common(2))))
