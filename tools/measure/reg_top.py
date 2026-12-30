"""12/26: what the highest registers of a compiled program are used for, and how many registers hold spilled scalars. reg_top.py <file.dxil> [how many of the top]"""
import sys,re,collections,os; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs,live_isa as L
f=sys.argv[1]; n=int(sys.argv[2]) if len(sys.argv)>2 else 6
r=regs.compile(f,keep=True); print({k:r.get(k) for k in('wave','v','s','scr','isa','threads')}); b=f+'.bin'
I=L.load(b); R,suc,live=L.analyse(I); c=[bin(x).count('1') for x in live]; print('peak alive',max(c),'at',c.index(max(c)),'of',len(I))
wl=collections.Counter(); 
for x in I:
    if x[1].startswith('v_writelane'): wl[re.match(r'v(\d+)',x[2])[1]]+=1
print('registers with spilled scalars:',dict(wl))
for v in range(r['v']-1,r['v']-1-n,-1):
    w=collections.Counter(); at=[]
    for i,x in enumerate(I):
        if v in R[i][0]or v in R[i][1]: w[x[1]]+=1; at.append(i)
    print(f'v{v}: used by {len(at)} instructions, {at[:1]}..{at[-1:]}',dict(w.most_common(4)),'alive at',sum(x>>v&1 for x in live))
