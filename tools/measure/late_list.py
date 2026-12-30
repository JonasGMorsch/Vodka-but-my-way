"""12/27: the main queue runs dry until the processor hands over its next list: when, who hands it over, and what that thread did before (with critical_path.py from there).
usage: late_list.py <name: xperf/<name>-dxg.gz, .pkl> [least ms=2.5]"""
import sys,gzip,collections as C,bisect
X='@WORK@/victory-cache/xperf/'; least=float(sys.argv[2])*1e3 if len(sys.argv)>2 else 2500; run={};iv=C.defaultdict(list);sub={};who={};pres=[]
for l in gzip.open(X+sys.argv[1]+'-dxg.gz','rt',encoding='utf-8',errors='replace'):
    if 'QueuePacket/win:' not in l[:60] or 'Unwait' in l[:60]: continue
    p=[x.strip() for x in l.split(',')]
    if not p[1].isdigit() or len(p)<12: continue
    k=p[0].split('/')[1:]; w,o=k[0],k[1].split(':')[1]; t,c,ty,sq=int(p[1]),p[9],p[10],p[11]
    if 'larp' not in p[2] and o=='Start': continue
    if w=='PresentQueuePacket' and o=='Start': pres.append(t)
    if w!='QueuePacket': continue
    if o=='Start': sub[c,ty,sq]=(t,int(p[3]))
    elif o=='Info': run.setdefault((c,ty,sq),t)
    elif (c,ty,sq) in run: iv[c].append((run.pop((c,ty,sq)),t,ty,sq)); 
T26=C.Counter(v[1] for k,v in sub.items())
def solid(c):
    end=n=0
    for s,e,ty,_ in sorted(v for v in iv[c] if v[2]=='0'): n+=max(0,e-max(s,end)); end=max(end,e)
    return n
cand=sorted(iv,key=lambda c:-solid(c))[:6]
if __name__=='__main__':
    for c in cand: print('  queue',c[-8:],'%.2f s of work, %d packets, by'%(solid(c)/1e6,len(iv[c])),C.Counter(sub[c,v[2],v[3]][1] for v in iv[c] if (c,v[2],v[3]) in sub).most_common(3))
main=cand[int(sys.argv[3]) if len(sys.argv)>3 else 0]; V=sorted(v for v in iv[main] if v[2]=='0'); end=0; G=[]
for s,e,ty,sq in V:
    q=sub.get((main,ty,sq))
    if end and s-end>=0 and q and q[0]-end>least: G.append((end,q[0],s,q[1]))
    end=max(end,e)
print('main queue',main,len(V),'packets;',len(G),'times dry for a late list')
if __name__=='__main__':
    for a,q,s,t in G: print('  at %.4f s dry %.1f ms, handed over by thread %d'%(a/1e6,(q-a)/1e3,t))
