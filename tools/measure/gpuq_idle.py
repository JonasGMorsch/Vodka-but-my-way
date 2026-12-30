"""How long the GPU has nothing to do (12/23). usage: py -3.11 -I gpuq_idle.py <dump>
A queue is busy from a render packet's run (or the one before it ending) to its done; waits, signals and presents do not count."""
import sys,collections
run={};iv=collections.defaultdict(list);pres=[]
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    h=l[:60]
    if 'DxgKrnl/QueuePacket/win:Info' in h or 'DxgKrnl/QueuePacket/win:Stop' in h:
        p=[x.strip() for x in l.split(',')]
        if not p[1].isdigit() or p[10]!='0': continue
        k=(p[9],p[11])
        if 'Info' in p[0]: run.setdefault(k,int(p[1]))
        elif k in run: iv[p[9]].append((run.pop(k),int(p[1])))
    elif 'PresentQueuePacket/win:Start' in l[:70] and 'larp' in l:
        p=l.split(','); pres.append(int(p[1]))
a,b=min(pres),max(pres); frames=len(pres)/2
def union(v):
    out=[]
    for s,e in sorted((max(s,a),min(e,b)) for s,e in v if e>a and s<b):
        if out and s<=out[-1][1]: out[-1][1]=max(out[-1][1],e)
        else: out.append([s,e])
    return out
print('%.2f s, %.0f real frames, %.1f fps'%((b-a)/1e6,frames,frames/((b-a)/1e6)))
for c,v in sorted(iv.items(),key=lambda x:-sum(e-s for s,e in union(x[1])))[:5]:
    print('  queue %s busy %5.1f%%  (%d packets)'%(c[-8:],100*sum(e-s for s,e in union(v))/(b-a),len(v)))
u=union([x for v in iv.values() for x in v]); busy=sum(e-s for s,e in u); g=[(y[0]-x[1])/1e3 for x,y in zip(u,u[1:])]
print('any queue busy %.1f%%; idle %.1f ms per real frame'%(100*busy/(b-a),(b-a-busy)/1e3/frames))
for m in (.1,.5,1,2,4): print('  idle gaps over %.1f ms: %4d, %.2f ms per real frame'%(m,sum(x>m for x in g),sum(x for x in g if x>m)/frames))
