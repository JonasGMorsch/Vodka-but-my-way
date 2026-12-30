"""12/27: where in the card's frame the engine's sleep ends, and how long from there to the hand-over of the next frame's list; in late frames and usual ones. usage: sleep_place.py <frames> <passes>"""
import sys,bisect,collections as C,numpy as np
W=[];S=[];F={}
for l in open(sys.argv[1],errors='replace'):
    p=l.split()
    if l[0]=='W' and len(p)>=10: W.append((int(p[1]),float(p[2]),float(p[5]),p[7],int(p[9])))
    elif l[0]=='S': S.append((int(p[7]),float(p[2]),int(p[1])))
    elif l[0]=='F': F[int(p[1])]=float(p[2])
# begin of the card's frame k by the clock on the wall: a pause's begin less how far into the frame its END lies, plus its length
B={}
for k,ms,at,h,t in W: B.setdefault(k,t+ms*1e3-at*1e3)
ks=sorted(B,key=lambda k:B[k]); bs=[B[k] for k in ks]; n=max(F); pos=[]
for t,ms,fr in S:
    if fr<n//3: continue
    i=bisect.bisect_right(bs,t)-1
    if i>=0 and t-bs[i]<6e4: pos.append(((t-bs[i])/1e3,ks[i]-fr,ms,F.get(ks[i],0)))
p=np.array(pos); print(len(p),'sleeps; end after the begin of a frame of the card (ms, 5/25/50/75/95%):',np.percentile(p[:,0],[5,25,50,75,95]).round(1),'; that frame less the one being recorded:',C.Counter(p[:,1].astype(int)).most_common(4))
P=[]
for l in open(sys.argv[2]):
    q=l.split()
    if len(q)==7: P.append((int(q[0]),int(q[0])+int(q[1])))
P.sort(); st=[];end=0;k=0
for a,b in P:
    if a>end+3000: st.append(a)
    end=max(end,b)
st=np.array(st); d=[]
for t,ms,fr in S:
    if fr<n//3: continue
    i=np.searchsorted(st,t)
    if i<len(st) and st[i]-t<4e4: d.append((st[i]-t)/1e3)
print('from the end of the sleep to the next wave (ms, 5/25/50/75/95%):',np.percentile(d,[5,25,50,75,95]).round(1))
late=[(t+float(h)*1e3,ms) for k,ms,at,h,t in W if h!='?' and ms>1.5 and float(h)>.6*ms and k>n//3 and ms<30]; ts=[s[0] for s in S]; L=[]
for t,ms in late:
    i=bisect.bisect_right(ts,t)-1
    if i>=0 and t-ts[i]<8e4: L.append((ms,(t-ts[i])/1e3,S[i][1]))
L=np.array(L); print(len(L),'late lists: %.1f ms late on average; the sleep before them ended %.1f ms earlier and had taken %.1f ms (usual sleeps %.1f)'%(*L.mean(0),np.mean([s[1] for s in S if s[2]>n//3])))
print('  of them the sleep was longer than the lateness: %.0f%%'%(100*np.mean(L[:,2]>L[:,0])), ' lateness that would be left without the sleep: %.1f ms'%np.maximum(0,L[:,0]-L[:,2]).mean())
