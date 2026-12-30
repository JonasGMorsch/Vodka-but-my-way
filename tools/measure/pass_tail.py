"""12/27: what the end of a wave hangs on: for each wave the pass that ends last, back through the pass that ended just before it began (on any thread). usage: pass_tail.py <passes> <frames>"""
import sys,io,contextlib,collections as C,numpy as np
src=open(__file__.replace('pass_tail.py','pass_waves.py'),encoding='utf8').read().split("def told(")[0]
with contextlib.redirect_stdout(io.StringIO()): exec(src)
U=[i for i in big[len(big)//3:] if i not in lateW]
for name,I in (('usual',U),('late',sorted(lateW))):
    lastk=C.Counter();chain=C.Counter();n=0; load=np.zeros(40); T=[]
    for i in I:
        w=W[i]; e=max(w,key=lambda x:x[0]+x[1]); lastk[nm(e[3])]+=1; x=e; path=[nm(x[3])]; t=x[0]
        while t-S[i][0]>150 and len(path)<8:
            c=[y for y in w if y[0]+y[1]<=t+30 and y is not x and y[1]>0]
            if not c: break
            y=max(c,key=lambda y:y[0]+y[1]); same=[z for z in c if z[2]==x[2]]; idle=t-(max(z[0]+z[1] for z in same) if same else S[i][0])
            path.append(('<w ' if idle>200 else '<b ')+nm(y[3] if idle>200 else max(same,key=lambda z:z[0]+z[1])[3])); x=y if idle>200 else max(same,key=lambda z:z[0]+z[1]); t=x[0]
        chain[' '.join(p.split('@')[0]+(p.split('@')[1][7:] if 0 else '') for p in path)]+=1
        for q in range(40): load[q]+=len({y[2] for y in w if y[0]<=S[i][0]+q*1000+500<y[0]+y[1]})
    print(name,len(I),'ends last:',lastk.most_common(6)); print('  threads at work by ms:',' '.join('%.1f'%x for x in load/len(I)))
    for k,v in chain.most_common(6): print('   %d%%'%(100*v/len(I)),k[:230])
