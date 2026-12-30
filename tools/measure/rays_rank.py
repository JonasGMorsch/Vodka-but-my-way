"""12/29: the card's ray, bounce light and reflection programs over whole runs, dearest first, and the same added up by family. usage: rays_rank.py <n> <run>..."""
import re,sys,collections as C
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs; N=regs.NAMES
R=re.compile(r'[Rr]ay|Trace|BVH|Gather|Probe|GI|Irradiance|Surfel|Radiance|Restir|ReSTIR|Reflection|Denois|SSR|Specular')
S=C.Counter();X=C.Counter();F=0
for r in sys.argv[2:]:
    for l in open(r+'/victory.log',encoding='utf8',errors='replace'):
        if "card's time per frame over" not in l: continue
        if float(re.search(r'worked ([\d.]+) ms',l)[1])<15: continue
        f=float(re.search(r'over (\d+) frames',l)[1]); F+=f
        for ms,x,k in re.findall(r'\| ([\d.]+) ms \(([\d.]+)x\) ([^|]+)',l):
            h=re.search(r'cs=([0-9a-f]{16})',k)
            if h: S[h[1]]+=f*float(ms); X[h[1]]+=f*float(x)
G=C.Counter();K=C.Counter();c=0;i=0
for h,v in S.most_common():
    n=' '.join(''.join(N.get(h,['?'])).split())
    if not R.search(n): continue
    g=re.sub(r'^\S+ CS_','',n); g=re.sub(r'(_[0-9]+)*(_[0-9a-f]{8})?$','',g); g=re.sub(r'_(RayBinning|ShaderBinning|BVH|Mi).*','',g); G[g]+=v/F; K[g]+=1; c+=v/F; i+=1
    if i<=int(sys.argv[1]): print('%6.3f ms %5.1fx sum %5.2f  %s %s'%(v/F,X[h]/F,c,h,n[:90]))
print('\n%d programs, %.2f ms; by family'%(i,c))
for g,v in G.most_common(45): print('%6.3f ms %3d  %s'%(v,K[g],g[:80]))
