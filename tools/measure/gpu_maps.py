"""How long the card's main queue stands in cycles of wait and signal with no work between (memory being remapped), 12/26. usage: gpu_maps.py <...-dxg.gz> [min hole ms=0.3]"""
import sys,gzip,re,collections as C
least=float(sys.argv[2]) if len(sys.argv)>2 else .3
own=C.Counter(); L=[]; pres=[]; page=[]; pg={}
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    p=[x.strip() for x in l.split(',')]
    if not p[1].isdigit() or len(p)<10: continue
    w,o=p[0].split('/')[1:]; t=int(p[1])
    if w=='PresentQueuePacket' and o.endswith('Start') and 'larp' in p[2]: pres.append(t)
    if w=='PagingQueuePacket' and len(p)>12:
        k=(p[10],p[11] if o.endswith('Info') else p[11])
        if o.endswith('Start'): pg[(p[11],p[12])]=(t,p[13])
        elif o.endswith('Stop') and (p[10],p[11]) in pg: a,op=pg.pop((p[10],p[11])); page.append((a,t,op))
    if w=='QueuePacket' and p[9].startswith('0xffffc'):
        if o.endswith('Start') and 'larp' in p[2]: own[p[9]]+=1
        L.append((t,o.split(':')[1],p[9],p[10],p[11]))
m=None; work=C.defaultdict(int); st={}
for t,o,c,y,s in L:
    if y=='0' and o=='Info': st.setdefault((c,s),t)
    elif y=='0' and o=='Stop' and (c,s) in st: work[c]+=t-st.pop((c,s))
m=max((c for c in own),key=lambda c:work[c]); F=len(pres)/2; n=0
# the queue's timeline: work intervals, and wait packets (4) done between
ev=[(t,o,y,s) for t,o,c,y,s in L if c==m and o in('Info','Stop')]; st={}; iv=[]; waits=[]
for t,o,y,s in ev:
    if o=='Info': st.setdefault((y,s),t)
    elif (y,s) in st:
        a=st.pop((y,s)); (iv if y=='0' else waits if y=='4' else []).append((a,t))
iv.sort(); H=[]; end=iv[0][1]
for a,b in iv[1:]:
    if a-end>least*1e3: H.append((end,a))
    end=max(end,b)
R=C.defaultdict(lambda:[0,0]); per=[]
for a,b in H:
    k=sum(a<=e<=b+50 for _,e in waits); g='no wait' if not k else '1 wait' if k==1 else '2-3 waits' if k<4 else '4-9 waits' if k<10 else '10 or more'
    R[g][0]+=1; R[g][1]+=b-a
    if k>3: per.append((b-a)/k)
print('%.0f frames; main queue: %.1f waits a frame, holes over %.1f ms:'%(F,len(waits)/F,least))
for g,(c,t) in sorted(R.items(),key=lambda x:-x[1][1]): print('  %-11s %5d holes  %6.2f ms a frame  mean %.1f ms'%(g,c,t/1e3/F,t/1e3/c))
if per: per.sort(); print('  one wait in the long rows takes %.2f ms (half are under)'%(per[len(per)//2]/1e3))
inh=[x for x in page if any(a<=x[0]<=b for a,b in H)]
print('paging jobs %.1f a frame, %d of them in holes; kinds in holes (operation: how many, mean ms): %s'%(len(page)/F,len(inh),[(k,len(v),round(sum(v)/len(v)/1e3,2)) for k,v in sorted(((o,[y-x for x,y,q in inh if q==o]) for o in {q for *_,q in inh}),key=lambda z:-len(z[1]))][:6]))
