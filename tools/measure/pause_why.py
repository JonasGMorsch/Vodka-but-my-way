"""12/27: why the graphics queue stood still: work handed over late by the processor, or a wait for a word or another queue. usage: pause_why.py <file of single frames> [least pause ms=0.1]"""
import sys,collections as C,numpy as np
least=float(sys.argv[2]) if len(sys.argv)>2 else .1; N={};F={};W=C.defaultdict(list)
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    p=l.split()
    if l[0]=='K': N[p[1]]=l.rstrip('\n').split(' ',2)[2]
    elif l[0]=='W' and len(p)>=9: W[int(p[1])].append((float(p[2]),p[4],float(p[5]),p[6],p[7],p[8]))
    elif l[0]=='F': F[int(p[1])]=(float(p[2]),float(p[3]))
NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
def nm(k):
    n=N.get(k,'?'); return NM.get(n[3:19],n)[:40] if n.startswith('cs=') else n[:40]
K=[k for k in sorted(F) if 22<F[k][0]<60 and F[k][1]>18]; ok=set(K); L=[];U=[]
for k in K:
    w=[F[j][0] for j in range(k-12,k+13) if j in ok]
    if len(w)>=18: m=np.median(w); (L if F[k][0]-m>3 else U).append(k)
f=lambda x:float('nan') if x=='?' else float(x)
def cause(w):
    ms,_,_,b,h,waits=w; late=f(h); told=[f(x[1:]) for x in waits.split(',') if x[0]=='t']; q=[x for x in waits.split(',') if x[0] in 'qb?']
    if late>.05 and late>=ms*.6: return 'handed over late, begun '+('late too' if f(b)>.05 else 'before')
    if told and max(told)>ms*.6: return 'waited for a word of the processor'
    if q: return 'waited for '+'/'.join(sorted(set(q)))
    return 'handed over in time, no wait seen'
for name,S in (('usual',U),('long',L)):
    c=C.Counter();n=C.Counter()
    for k in S:
        for w in W[k]:
            if w[0]>=least: c[cause(w)]+=w[0]/len(S); n[cause(w)]+=1
    print('%s: %d frames of %.1f ms, pauses %.2f ms'%(name,len(S),np.mean([F[k][0] for k in S]),sum(c.values())))
    for k,v in c.most_common(): print('   %.2f ms (%d times) %s'%(v,n[k],k))
big=sorted(((w,k) for k in K for w in W[k] if w[0]>3),reverse=True); print('over 3 ms:',len(big))
c=C.Counter((cause(w),nm(w[1])) for w,_ in big)
for k,v in c.most_common(12): print('  ',v,*k,sep=' | ')
print('lengths, begun, handed, waits of the 14 longest:')
for w,k in big[:14]: print('   %.1f ms at %.0f of a %.0f ms frame, begun %s handed %s waits %s [%s]'%(w[0],w[2],F[k][0],w[3],w[4],w[5],nm(w[1])))
if '--each' in sys.argv:
    print('each long frame: length (work): pauses over 0.4 ms as length@place begun/handed waits [list behind]')
    for k in L: print('  %d %.1f (%.1f; before %.1f, behind %.1f): '%(k,*F[k],F.get(k-1,(0,))[0],F.get(k+1,(0,))[0])+'; '.join('%.1f@%.0f %s/%s %s [%s]'%(w[0],w[2],w[3],w[4],w[5],nm(w[1])[:22]) for w in W[k] if w[0]>.4 or w[0]==max(x[0] for x in W[k])))
