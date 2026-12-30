"""12/28: what the driver really gives our programs against the console's registers: whose waves on a SIMD are fewer than there. usage: over_console.py <pack> [cache-all.jsonl]"""
import json,collections,sys,struct
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
R=[json.loads(l) for l in open(sys.argv[2] if len(sys.argv)>2 else '@WORK@/victory-cache/rga/cache-all.jsonl')]; f,K=regs.rows(sys.argv[1]); W={}
for k,row in K.items(): f.seek(row[0]+row[2]); W['%016x%016x'%struct.unpack_from('<QQ',f.read(20),4)[::-1]]=('%016x'%k[0],k[1])
N={0:'pixel',1:'vertex',2:'pixel',3:'compute',4:'mesh'}; best={}; HW={'.cs':(3,),'.ps':(0,2),'.gs':(4,1),'.vs':(1,)}
for r in R:
    for x in r['api'].split():
        w=W.get(x.split('=')[1])
        if w and w[1] in HW[r['hw']] and w[1]!=0: best[w]=r
T=collections.Counter(); worse=[]
for (h,s),r in best.items():
    c=regs.C.get(h+'.'+N[s]); T[N[s]]+=1
    if not c: continue
    ours=regs.fit(r['v'],r['wave']); con=regs.fit(c[1],c[0]); T[N[s]+' with the console\'s']+=1
    if ours[1]<con[1]: T[N[s]+' fewer threads at once than there']+=1; worse.append((con[1]-ours[1],h,N[s],r['wave'],r['v'],c,ours,con))
print(dict(T)); json.dump([[w[1],w[2],w[3],w[4],w[5]] for w in worse],open('@WORK@/victory-cache/rga/over-console.json','w'))
