"""Who asks for ray-tracing structures and copies (12/26), from LARP_RT_BUILD_LOG=400000 on a build with the call log. usage: rt_calls.py <victory.log> [last seconds=40]"""
import re,sys,collections as C
sys.path.insert(0,'@WORK@/victory-cache/scripts'); from titlebase import base; B=base()
G=C.defaultdict(lambda:[0,0,None]); L=[l for l in open(sys.argv[1],encoding='utf-8',errors='replace') if 'rt call: ' in l]
sec=lambda l:(lambda t:int(t[1])*3600+int(t[2])*60+float(t[3]))(re.search(r'T(\d+):(\d+):([\d.]+)Z',l)); keep=float(sys.argv[2]) if len(sys.argv)>2 else 40; end=sec(L[-1]); K=0
for l in L:
    if sec(l)<end-keep: continue
    k=re.search(r'rt call: (\w+)',l)[1]; ch=' < '.join('%x'%(int(x,16)-B) if 0<=int(x,16)-B<0xc000000 else '?' for x in l.rsplit(' by ',1)[1].split()[:9]); m=re.search(r' n=(\d+)',l)
    g=G[k,ch]; g[0]+=1; g[1]+=int(m[1]) if m else 1; g[2]=l
for (k,ch),(n,s,x) in sorted(G.items(),key=lambda x:-x[1][1])[:18]: print('%-7s %6d calls %7d structures  %s'%(k,n,s,ch))
