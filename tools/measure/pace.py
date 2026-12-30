"""12/27: how evenly the card finishes real frames against how evenly they are handed over (presents). usage: pace.py <dxg.gz>"""
import sys,numpy as np
exec(open('spike_trace.py',encoding='utf8').read().split('def union')[0]); import collections as C
main=max((c for c in iv if c[1]=='0' and 'larp' in who[c[0]].most_common(1)[0][0]),key=lambda c:sum(e-s for s,e in iv[c])); V=sorted((e,s) for s,e in iv[main]); T=[];end=0
for e,s in V: a=max(s,end); T.append((a,e,(e-a)/1e3)); end=max(end,e)
# a frame of the card: from one long geometry packet (over 6 ms alone, the first of two or three such) to the next: take the packet with the 0.05 ms length (one a frame) as its mark
P=np.array(sorted(pres)); F=len(P)/2
def mark(lo,hi): return np.array([t[1] for t in T if lo<=t[2]<hi])
best=None
for lo,hi in ((.03,.07),(.25,.45),(.45,.65),(1.6,2.9)):
    m=mark(lo,hi)
    if .93<len(m)/F<1.07 and (best is None or abs(len(m)/F-1)<abs(len(best)/F-1)): best=m
if best is None: raise SystemExit('no packet that comes once a frame')
G=np.diff(best)/1e3; G=G[(G>15)&(G<60)]
o=min((0,1),key=lambda o:np.var(np.diff(P[o::2]))); R=np.diff(P[o::2])/1e3; H=np.diff(P)/1e3
q=lambda x:'mean %.1f, spread %.2f, 95%% %.1f, 99%% %.1f, most %.1f ms; 1%% low %.1f fps'%(x.mean(),x.std(),*np.percentile(x,[95,99]),x.max(),1000/np.sort(x)[-max(1,len(x)//100):].mean())
print('the card finishes:',q(G)); print('handed over:      ',q(R)); a,b=H[o::2],H[o+1::2]; n=min(len(a),len(b)); print('from one picture to the next: first half %.1f +- %.1f, second half %.1f +- %.1f ms'%(a[:n].mean(),a[:n].std(),b[:n].mean(),b[:n].std()))
