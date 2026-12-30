"""12/28: which programs of a pack spill, by what the driver really compiled for the game (tools/spillcache reads its cache in seconds). usage: spill_who.py <pack>[,<folder of .dxil that run instead>...] [cache-all.jsonl]"""
import json,collections,sys,struct,glob,os
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
a=sys.argv[1].split(','); J=sys.argv[2] if len(sys.argv)>2 else '@WORK@/victory-cache/rga/cache-all.jsonl'
R=[json.loads(l) for l in open(J)]; f,K=regs.rows(a[0]); W={}; hx=lambda b:'%016x%016x'%struct.unpack_from('<QQ',b,4)[::-1]
for k,row in K.items(): f.seek(row[0]+row[2]); W.setdefault(hx(f.read(20)),[]).append(('%016x'%k[0],k[1]))
for d in a[1:]:
    for p in glob.glob(d+'/*.dxil'): W.setdefault(hx(open(p,'rb').read(20)),[]).append((os.path.basename(p).split('.')[0],os.path.basename(p).split('.')[1]+' (folder)'))
seen=set(); sp={}; pairs=collections.Counter()
for r in R:
    for x in r['api'].split():
        st,h=x.split('=')
        if h in W: seen.add((h,W[h][0][1]))
    if r['scr']:
        ks=[W.get(x.split('=')[1]) for x in r['api'].split()]
        if ks and all(ks): sp.setdefault((r['hw'],r['api']),[]).append(r)
C=collections.Counter(k[1] for k in K); print('programs in the pack by stage (0 pixel with quad mask, 1 vertex, 2 pixel, 3 compute, 4 mesh):',dict(C)); print('of them compiled for the game:',dict(collections.Counter(s for _,s in seen)))
print(len(sp),'program sets of today\'s pack spill; old packs besides:',len({(r['hw'],r['api']) for r in R if r['scr']})-len(sp))
for (hw,api),v in sorted(sp.items(),key=lambda z:-max(r['scr'] for r in z[1])):
    r=v[0]; print(hw,' '.join('%s %s'%(x.split('=')[0],W[x.split('=')[1]][0][0]) for x in api.split()),'| %d bytes, wave %d, v %d, group %s lds %d, %d pipelines |'%(max(r['scr'] for r in v),r['wave'],r['v'],r['grp'],r['lds'],len(v)),' '.join(regs.NAMES.get(W[api.split()[-1].split('=')[1]][0][0],['?']))[:70].strip())
