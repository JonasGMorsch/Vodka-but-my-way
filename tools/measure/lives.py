"""Streamed memory's life beside the reads (12/26): who throws out what is loaded again. usage: lives.py [reads file] [from s] [to s]"""
import sys,collections as C
sys.path.insert(0,'@WORK@/victory-cache/scripts'); from titlebase import base; B=base()
p=sys.argv[1] if len(sys.argv)>1 else '@WORK@/victory-cache/reads.txt'; lo=float(sys.argv[2]) if len(sys.argv)>2 else 25; hi=float(sys.argv[3]) if len(sys.argv)>3 else 1e9
T0=None; R=[]
for l in open(p,encoding='utf-8',errors='replace'):
    a=l.split()
    if a[:1]==['#']: T0=int(a[1])
    elif len(a)==8: R.append((int(a[0])/1e3,a[1],int(a[2]),int(a[3]),int(a[4]),int(a[6],16),a[7]))
A=[];F=[];Q=[];S=[];V=[]
for l in open(p+'.lives',encoding='utf-8',errors='replace'):
    a=l.split()
    try:
        t=(int(a[1])-T0)/1e3
        if a[0]=='a': A.append((t,int(a[2],16),int(a[3]),int(a[4]),int(a[5])))
        elif a[0]=='f': F.append((t,int(a[2],16),int(a[3]),tuple(int(x,16) for x in a[4:])))
        elif a[0]=='r': Q.append((t,int(a[2])))
        elif a[0]=='c' and len(a)>=25: S.append((t,)+tuple(int(x) for x in a[2:25]))
        elif a[0]=='v' and len(a)>=15: V.append((t,)+tuple(int(x) for x in a[2:15]))
    except (ValueError,IndexError): pass
end=min(hi,max(r[0] for r in R)); D=end-lo; W=lambda L:[x for x in L if lo<=x[0]<=end]; mb=lambda v:v/1048576
print('from %.0f to %.0f s: handed out %.0f MB/s in %.0f maps/s, given back %.0f MB/s, refused %d times'%(lo,end,sum(mb(x[2]) for x in W(A))/D,len(W(A))/D,sum(mb(x[2]) for x in W(F))/D,len(W(Q))))
print('  s   pool MB /budget starved | uses of the ten texture categories, MB, against their budgets')
step=max(1,len(W(S))//14)
for s in W(S)[::step]: print('%5.1f %6.0f /%6.0f %d | %s'%(s[0],mb(s[1]),mb(s[2]),s[3],' '.join('%.0f/%.0f'%(mb(u),mb(b)) for u,b in zip(s[4:14],s[14:24]))))
over=C.Counter(); [over.update([i]) for s in W(S) for i in range(10) if s[4+i]>s[14+i]]; print('share of the time over its budget, by category:',{k:'%.0f%%'%(100*v/max(1,len(W(S)))) for k,v in sorted(over.items())}, 'pool within 1%% of its budget: %.0f%%'%(100*sum(s[1]>.99*s[2] for s in W(S))/max(1,len(W(S)))))
import struct
if W(V):
    print('  s   traffic: most, vehicle share, kept | vehicles a+b, people a+b, props | on the way two | over the whole, vehicles fit, people fit')
    for v in W(V)[::max(1,len(W(V))//14)]: print('%5.1f  %5.0f %.2f %4.0f | %5.0f+%-5.0f %5.0f+%-5.0f %5.0f | %5.0f %5.0f | %d %d %d'%((v[0],mb(v[1]),struct.unpack('<f',struct.pack('<I',v[2]))[0])+tuple(mb(x) for x in v[3:11])+v[11:14]))
    n=len(W(V)); print('share of the time: over the whole %.0f%%, vehicles do not fit %.0f%%, people do not fit %.0f%%'%tuple(100*sum(c)/n for c in ([v[11]!=0 for v in W(V)],[v[12]==0 for v in W(V)],[v[13]==0 for v in W(V)])))
# how long a map lives, and who ends it
live={}; L=[]
for x in sorted([(a[0],0,a) for a in A]+[(f[0],1,f) for f in F],key=lambda x:x[0]):
    if x[1]==0: live[x[2][1]]=x[2]
    elif x[2][1] in live: a=live.pop(x[2][1]); L.append((x[0]-a[0],a,x[2]))
L=[l for l in L if lo<=l[2][0]<=end]; h=C.Counter()
for d,a,f in L: h['<0.1' if d<.1 else '<0.5' if d<.5 else '<1.5' if d<1.5 else '<5' if d<5 else '<20' if d<20 else 'more']+=mb(a[2])
print('MB/s given back by age, s:',{k:round(v/D,1) for k,v in h.items()})
nm=lambda x:'%x'%(x-B) if 0<=x-B<0xc000000 else 'own'
for name,sel in (('young (under 1.5 s)',lambda d:d<1.5),('older',lambda d:d>=1.5)):
    c=C.Counter(); n=C.Counter()
    for d,a,f in L:
        if sel(d): k=' < '.join(nm(x) for x in f[3] if 0<=x-B<0xc000000)[:150]; c[k]+=mb(a[2]); n[k]+=1
    print('given back %s, MB/s and maps/s by who:'%name); [print('  %6.1f %6.1f  %s'%(v/D,n[k]/D,k)) for k,v in c.most_common(8)]
