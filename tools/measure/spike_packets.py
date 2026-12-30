"""12/27: which of the main queue's packets take longer in single long real frames. A frame begins with the packet that follows the frame's last (cut at the longest regular packet pattern: the packets of a
frame are matched by their order from the first packet handed in after each second present). usage: spike_packets.py <dxg.gz> [more ms=3]"""
import sys,numpy as np
need=float(sys.argv[2])*1e3 if len(sys.argv)>2 else 3000; exec(open('spike_trace.py',encoding='utf8').read().split('def union')[0])
def union(v): return v
import collections as C
main=max((c for c in iv if c[1]=='0' and 'larp' in who[c[0]].most_common(1)[0][0]),key=lambda c:sum(e-s for s,e in iv[c])); V=sorted((s,e) for s,e in iv[main]); T=[];end=0
rs={v:k for k,v in run.items()}
for s,e in sorted(V,key=lambda x:x[1]): a=max(s,end); T.append((a,e,(e-a)/1e3)); end=max(end,e)
# frames: the packets between ends that lie at the same place of the pattern: cut behind the packet that ends last before each second present
P=sorted(pres); best=min((0,1),key=lambda o:np.var(np.diff(P[o::2])[:300])); P=P[best::2]; F=[]; i=0
for a,b in zip(P,P[1:]):
    f=[t for t in T if a<=t[1]<b]; F.append((b-a,f))
n=C.Counter(len(f) for _,f in F).most_common(1)[0][0]; d=np.array([x[0] for x in F]); loc=np.array([np.median(d[max(0,i-12):i+13]) for i in range(len(d))])
print('%d frames, most have %d packets'%(len(F),n)); ok=[i for i in range(len(F)) if len(F[i][1])==n]; M={i:np.array([t[2] for t in F[i][1]]) for i in ok}
S=[i for i in ok if need<d[i]-loc[i]<30000 and 12<i<len(F)-12]; med=np.median([M[i] for i in ok],0); print('usual packets (ms):',' '.join('%.2f'%x for x in med))
for i in S: near=[M[k] for k in ok if 1<abs(k-i)<10]; m=np.mean(near,0); print('  frame %d, %.1f ms against %.1f: '%(i,d[i]/1e3,loc[i]/1e3)+' '.join('%+.1f'%x for x in M[i]-m))
if S: print('  on average: '+' '.join('%+.2f'%x for x in np.mean([M[i]-np.mean([M[k] for k in ok if 1<abs(k-i)<10],0) for i in S],0)))
