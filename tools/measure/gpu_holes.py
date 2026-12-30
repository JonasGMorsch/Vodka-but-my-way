"""The longest holes of the card's main queue and what the CPU and the other queues do in them (12/26).
usage: gpu_holes.py <...-dxg.gz> <pack.pkl> [rows=14] [min ms=1]"""
import sys,gzip,pickle,re,bisect,collections as C
rows=int(sys.argv[3]) if len(sys.argv)>3 else 14; least=float(sys.argv[4]) if len(sys.argv)>4 else 1
E=[]
for l in gzip.open(sys.argv[1],'rt',encoding='utf-8',errors='replace'):
    p=[x.strip() for x in l.split(',')]
    if p[1].isdigit() and len(p)>=12: k=p[0].split('/')[1:]; E.append((int(p[1]),k[0],k[1].split(':')[1],p[2],p[3],p[9],p[10],p[11]))
own=set(); run={}; sub={}; iv=C.defaultdict(list); wt=C.defaultdict(list); w0={}; pres=[]
for t,w,o,pr,th,c,ty,sq in E:
    if w=='PresentQueuePacket' and o=='Start' and 'larp' in pr: pres.append(t)
    if w!='QueuePacket': continue
    if o=='Start' and 'larp' in pr: own.add(c)
    if ty=='0':
        if o=='Start': sub[c,sq]=(t,th)
        elif o=='Info': run.setdefault((c,sq),t)
        elif (c,sq) in run: iv[c].append((run.pop((c,sq)),t)+sub.get((c,sq),(None,'')))
    elif o=='Start': w0[c,sq]=(t,ty)
    elif o=='Stop' and (c,sq) in w0: a,y=w0.pop((c,sq)); wt[c].append((a,t,y))
Q=sorted((c for c in iv if c in own),key=lambda c:-sum(x[1]-x[0] for x in iv[c])); m=Q[0]; v=sorted(iv[m],key=lambda x:x[0]); F=(max(pres)-min(pres))/len(pres)*2
H=[]; end=v[0][1]
for s,e,q,th in v[1:]:
    if s-end>least*1e3: H.append((s-end,end,s,q or s,th))
    end=max(end,e)
H.sort(reverse=True); tot=sum(h[0] for h in H); n=(max(pres)-min(pres))/F
print('%d holes over %.1f ms in %.0f frames, %.2f ms a frame; by hour of the trace: %s'%(len(H),least,n,tot/1e3/n,C.Counter(h[1]//1000000 for h in H).most_common(8)))
D=pickle.load(open(sys.argv[2],'rb')); FN,st,N=D['F'],D['st'],D['names']; ev=C.defaultdict(list)
for t,new,old,cpu,why in D['cs']: ev[new].append((t,1)); ev[old].append((t,0))
rd=C.defaultdict(list)
for t,who,whom,ours in D['rd']: rd[whom].append((t,who))
g=lambda x:('T!' if 'larp-image' in FN[x] else '' if FN[x].startswith('larp-134') else FN[x].split('!')[0][:8]+'!')+re.sub(r'<.*','',FN[x].split('!',1)[-1]).replace('larp_gpu::','')[:58]
SK=('ntos','ntdll','KERNELBASE','KernelBase','kernel32','hal','win32')
def stack(s,k=4): 
    u=[x for x in (s or ()) if not FN[x].startswith(SK)][:k]; return ' < '.join(g(x) for x in u) or '?'
sm=C.defaultdict(list)
for t,tid in D['sm']: sm[tid].append(t)
KEY=[t for t,nm in N.items() if re.search(r'submit|relay|present|xefg|lander|copy',nm or '',re.I)]
def at(tid,a,b):
    e=ev[tid]; i=bisect.bisect_left(e,(a,)); on=a if i and e[i-1][1] else None; r=0; w=C.Counter(); off=None if on else (e[i-1][0] if i else a); last=a
    for t,k in e[i:]:
        if k:
            s=st.get((t,tid)); w[stack(s)]+=min(t,b)-last; on=t
            if t>=b: on=None; break
        else:
            if on is not None: r+=min(t,b)-on
            on=None; last=t
            if t>=b: break
    if on is not None: r+=b-on
    j=bisect.bisect_left(sm[tid],a); z=C.Counter(stack(st.get((x,tid)),3) for x in sm[tid][j:bisect.bisect_right(sm[tid],b)])
    return r,z.most_common(1),w.most_common(1)
for d,a,b,q,th in H[:rows]:
    print('\n%.1f ms at %.3f s: next work handed in %+.1f ms after it began (thread %s)'%(d/1e3,a/1e6,(q-a)/1e3,N.get(int(th) if th.isdigit() else th,th)))
    for c in Q[1:]:
        o=[(max(x[0],a),min(x[1],b),x[2]) for x in iv[c] if x[0]<b and x[1]>a]
        if o: print('   queue %s works %.1f ms, until %+.1f before the hole ends; its work handed in %s'%(c[-8:],sum(y-x for x,y,_ in o)/1e3,(b-max(y for _,y,_ in o))/1e3,['%+.1f'%((s-a)/1e3) for *_,s in o if s][-3:]))
    x=[(z[0],z[2]) for z in wt[m] if z[0]<b and a<z[1]<=b+300]; print('   waits of the queue ended in it: ',[('%+.1f'%((s-a)/1e3),y) for s,y in x][:4])
    for tid in KEY:
        r,z,w=at(tid,a,b)
        if r>.15*d or (w and 'submit' in N[tid]): print('   %-20s ran %.1f %s | slept %s'%(N[tid][:20],r/1e3,z[0][0][:150] if z else '',('%.1f %s'%(w[0][1]/1e3,w[0][0][:170])) if w else ''))
