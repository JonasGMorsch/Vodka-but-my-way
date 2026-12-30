"""One thread's own time by function, inclusive, ms per frame, and how long each visit to a function lasts (12/24).
usage: thread_incl.py <pack> <image.dll> <base> <fps> <tid> [rows]"""
import sys,pickle,bisect,collections,re,struct
a=sys.argv; D=pickle.load(open(a[1],'rb')); d=open(a[2],'rb').read(); base=int(a[3],16); fps=float(a[4]); W=int(a[5]); rows=int(a[6]) if len(a)>6 else 45; F=D['F']; st=D['st']
pe=struct.unpack_from('<I',d,60)[0]; ns=struct.unpack_from('<H',d,pe+6)[0]; so=struct.unpack_from('<H',d,pe+20)[0]; pr,ps=struct.unpack_from('<II',d,pe+24+112+24); sec=[struct.unpack_from('<8sIIII',d,pe+24+so+40*i) for i in range(ns)]
off=lambda r: next((r-q[2]+q[4] for q in sec if q[2]<=r<q[2]+max(q[1],q[3])),None)
o=off(pr); R=sorted(x for x in (struct.unpack_from('<III',d,o+12*i) for i in range(ps//12)) if x[0]); S0=[x[0] for x in R]
def nm(f):
    m=re.match(r'"Unknown"!0x([0-9a-f]+)$',f)
    if m:
        p=int(m[1],16)-base
        if not 0<=p<0xb06d000: return '?'
        i=bisect.bisect_right(S0,p)-1; g=R[i] if i>=0 and p<R[i][1] else None; r=p&~0xff
        if g:
            for _ in range(8):
                u=off(g[2])
                if u is None or not d[u]>>3&4: break
                g=struct.unpack_from('<III',d,u+4+2*((d[u+2]+1)&~1))
            r=g[0]
        return 'T:%x'%r
    f=re.sub(r'<[^<>]*>','',f.replace('larp-134-v6.exe!','')); return f[-60:]
NM=[nm(f) for f in F]; T0=D['cs'][0][0]; T1=D['cs'][-1][0]; fr=(T1-T0)/1e6*fps
I=collections.Counter(); S=collections.Counter(); n=0; tot=0; on=None
for t,new,old,cpu,why in D['cs']:
    if new==W: on=t
    elif old==W and on is not None: tot+=t-on; on=None
sm=[t for t,x in D['sm'] if x==W]; w=tot/len(sm)/1e3/fr
for t in sm:
    v=[NM[i] for i in st.get((t,W),())]
    for q in set(v): I[q]+=1
    if v: S[v[0]]+=1
print('thread %d: %.2f ms a frame, %d samples, one sample = %.4f ms a frame'%(W,tot/1e3/fr,len(sm),w))
print('inclusive'); [print('  %6.2f  %s'%(v*w,k)) for k,v in I.most_common(rows)]
print('self'); [print('  %6.2f  %s'%(v*w,k)) for k,v in S.most_common(22)]
