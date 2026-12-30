"""12/27: the passes the title records in a frame, one by one (LARP_SUBRENDER_TIMES_FILE), in frames whose list came late and in usual ones: how long the wave takes, how full the
threads are, which pass ends last, which grow. usage: pass_waves.py <passes file> <file of single frames>"""
import sys,bisect,collections as C,numpy as np
P=[]
for l in open(sys.argv[1]):
    p=l.split()
    if len(p)==7: P.append((int(p[0]),int(p[1]),int(p[2]),(int(p[3]),p[4],p[5],p[6])))
P.sort(); L=[]
for l in open(sys.argv[2],errors='replace'):
    p=l.split()
    if l[0]=='W' and len(p)>=10 and p[7]!='?' and p[6]!='?': L.append((int(p[9]),float(p[2]),float(p[7]),float(p[6])))
late=sorted((t+int(h*1e3),ms) for t,ms,h,b in L if ms>1.5 and h>.6*ms and ms<30)
# waves: a gap of 0.3 ms and more in which nobody records begins a new one... frames overlap less than that; else the first phase of the most usual first ones
W=[];end=0;cur=[]
for x in P:
    if cur and x[0]>end+250: W.append(cur); cur=[]
    cur.append(x); end=max(end,x[0]+x[1])
W.append(cur); W=[w for w in W if len(w)>8]
S=[(w[0][0],max(a+d for a,d,_,_ in w)) for w in W]; print(len(P),'passes,',len(W),'waves, middle',np.median([len(w) for w in W]),'passes;',len(late),'late lists')
size=C.Counter(len(w) for w in W).most_common(6); print('sizes',size)
nm=lambda k:'phase %d @%s%s%s'%(k[0],k[1],' light%s'%k[2] if k[2]!='0' else '',' part%s'%k[3] if k[3]!='0' else '')
big=[i for i,w in enumerate(W) if len(w)>.7*np.median([len(w) for w in W[len(W)//3:]])]; st=[S[i][0] for i in big]; per=np.diff(st)/1e3
last=C.Counter(); lateW=set()
for t,ms in late:
    j=bisect.bisect_right(st,t)-1
    if j<0: continue
    w=W[big[j]]; lateW.add(big[j]); e=max((x for x in w if x[0]+x[1]<=t+60),key=lambda x:x[0]+x[1],default=None)
    if e: last[nm(e[3]),'%s'%('just before' if t-(e[0]+e[1])<400 else 'earlier')]+=1
print('late lists fall in',len(lateW),'waves; the pass that ended before the hand-over:')
for k,v in last.most_common(10): print('  ',v,*k)
def told(I,name):
    d=[(S[i][1]-S[i][0])/1e3 for i in I]; b=[sum(x[1] for x in W[i])/1e3 for i in I]; n=[len({x[2] for x in W[i]}) for i in I]
    print('%s: %d waves, %.1f ms long (90%% %.1f), %.1f ms of passes on %.1f threads: %.0f%% full'%(name,len(I),np.mean(d),np.percentile(d,90),np.mean(b),np.mean(n),100*np.sum(b)/np.sum(np.array(d)*n)))
U=[i for i in big[len(big)//3:] if i not in lateW]; Lw=sorted(lateW); told(U,'usual'); told(Lw,'late ')
def table(I):
    c=C.defaultdict(list); s=C.defaultdict(list); f=C.defaultdict(list)
    for i in I:
        for a,d,_,k in W[i]: c[k].append(d/1e3); s[k].append((a-S[i][0])/1e3); f[k].append((a+d-S[i][0])/1e3)
    return c,s,f
u,us,uf=table(U); l,ls,lf=table(Lw)
print('longest passes: ms usual -> late | begin usual -> late | end usual -> late')
for k in sorted(l,key=lambda k:-np.mean(l[k])*len(l[k]))[:22]:
    if k in u: print('  %-34s %5.2f -> %5.2f | %5.1f -> %5.1f | %5.1f -> %5.1f   (%.1f a wave)'%(nm(k),np.mean(u[k]),np.mean(l[k]),np.mean(us[k]),np.mean(ls[k]),np.mean(uf[k]),np.mean(lf[k]),len(l[k])/len(Lw)))
