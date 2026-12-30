"""Every item of the card-time line, averaged over the last 9 blocks, setting B minus setting A.
usage: py -3 -I carddiff.py <tag> <settingA> <settingB>"""
import re,sys,collections as C
B='@WORK@/GTA6/PrivateBuildV6/'; I=open(B+'logs/ab-interleave.txt','rb').read().replace(b'\0',b'').decode('utf-8','replace')
def items(run):
    t=open(B+'benchmarks/'+run+'/victory.log',encoding='utf-8',errors='replace').read()
    L=[l for l in t.splitlines() if "card's time by what ran" in l][-9:]; d=C.Counter()
    for l in L:
        l=l.split("card's time by what ran",1)[1]
        for k,v in re.findall(r'([^,;:()]{3,90}?) ([0-9]+\.[0-9]+)(?= \(|,|;|$| of)',l): d[k.strip()]+=float(v)/len(L)
    return d,L
def mean(s):
    R=re.findall(r'(?m)^%s-\d+-%s exit=0 run=(\S+)'%(sys.argv[1],s),I); T=C.Counter()
    for r in R:
        d,L=items(r)
        for k,v in d.items(): T[k]+=v/len(R)
    return T,L
a,L=mean(sys.argv[2]); b,_=mean(sys.argv[3])
for k in sorted(set(a)|set(b),key=lambda k:-abs(b[k]-a[k]))[:28]: print('%+.2f  %.2f -> %.2f  %s'%(b[k]-a[k],a[k],b[k],k[:100]))
if len(sys.argv)>4: print(L[-1][:3000])
