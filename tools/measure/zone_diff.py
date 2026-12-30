"""Card time per zone of two drives' logs, last 9 blocks. usage: zone_diff.py <logA> <logB> [~regex]"""
import re,sys,collections as C
def z(p):
    L=[l for l in open(p,encoding='utf-8',errors='replace') if "card's time by what ran" in l][-9:]; d=C.Counter()
    for l in L:
        for n,v in re.findall(r'(?:^|[;,|] ?)([^;,|]{3,70}?) ([0-9]+\.[0-9]+)(?= |;|,|\||$|\()',l): d[n.strip()]+=float(v)/len(L)
    return d,L
a,la=z(sys.argv[1]); b,_=z(sys.argv[2])
if not a: print(la[-1:] and la[-1][:1500])
rx=re.compile(sys.argv[3][1:],re.I) if len(sys.argv)>3 else None
R=sorted(((b[k]-a[k],k) for k in set(a)|set(b)),key=lambda x:-abs(x[0]))
for d,k in ([r for r in R if rx.search(r[1])] if rx else R[:22]): print('%+6.2f  %6.2f > %6.2f  %s'%(d,a[k],b[k],k))
