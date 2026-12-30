"""12/27: the main queue's gaps after its work was handed in: behind which other queue's packet it starts again, how long that packet ran, and by whom it was handed in; and how the gaps lie by frames.
usage: gap_whose.py <dxg.gz> [least ms=0.1]"""
import sys,gzip,bisect,collections as C
least=float(sys.argv[2])*1e3 if len(sys.argv)>2 else 100; sub={};run={};iv=C.defaultdict(list);pres=[];game=set();who={}
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    if 'QueuePacket/win:' not in l[:60] or 'Unwait' in l[:60]: continue
    p=[x.strip() for x in l.split(',')]
    if not p[1].isdigit() or len(p)<12: continue
    k=p[0].split('/')[1:]; w,o=k[0],k[1].split(':')[1]; t,pr,c,ty,sq=int(p[1]),p[2],p[9],p[10],p[11]
    if w=='PresentQueuePacket' and o=='Start' and 'larp' in pr: pres.append(t)
    if w!='QueuePacket' or ty!='0': continue
    if o=='Start':
        sub[c,sq]=(t,p[3])
        if 'larp' in pr: game.add(c)
    elif o=='Info': run.setdefault((c,sq),t)
    elif (c,sq) in run: iv[c].append((run.pop((c,sq)),t,*sub.get((c,sq),(None,'?'))))
iv={c:sorted(v) for c,v in iv.items() if c in game}; tot={c:sum(e-s for s,e,*_ in v) for c,v in iv.items()}; m=max(tot,key=tot.get); a,b=min(pres),max(pres); F=len(pres)/2
E=sorted((e,s,q,th,c) for c,v in iv.items() if c!=m for s,e,q,th in v); X=[x[0] for x in E]; G=C.defaultdict(lambda:[0,0,0,0,C.Counter()]); end=iv[m][0][1]; late=0
for s,e,q,th in iv[m][1:]:
    if s>end and a<s<b:
        h=max(end,min(q or s,s)); late+=h-end; g=s-h
        if g>least:
            i=bisect.bisect_right(X,s+30)-1; r=E[i] if i>=0 and X[i]>max(h,s-300) else None
            k=G[r[4][-8:] if r else 'no packet ends there']; k[0]+=1; k[1]+=g
            if r: k[2]+=r[1]-r[0] if 0 else r[0]-r[1]; k[3]+=max(0,r[1]-(r[2] or r[1])); k[4][r[3]]+=1
    end=max(end,e)
print('%.1f frames, main %s; late %.2f ms a frame'%(F,m[-8:],late/1e3/F))
for c,v in sorted(iv.items(),key=lambda x:-tot[x[0]]): print('  queue %s: %5.2f ms a frame, %5.1f packets a frame, handed in by %s'%(c[-8:],tot[c]/1e3/F,len(v)/F,C.Counter(x[3] for x in v).most_common(2)))
for k,v in sorted(G.items(),key=lambda x:-x[1][1]): print('waits that end with %s: %.2f a frame, %.2f ms a frame, %.2f ms each; that packet ran %.2f ms, had stood in its line %.2f ms, threads %s'%(k,v[0]/F,v[1]/1e3/F,v[1]/1e3/v[0],v[2]/1e3/v[0],v[3]/1e3/v[0],v[4].most_common(2)))
