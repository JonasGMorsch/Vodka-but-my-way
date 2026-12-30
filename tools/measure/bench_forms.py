"""12/29: collects forms for the bench in the game (forms.rs): different ones only, numbered so that every fourth turn all programs run as the pack has them.
usage: bench_forms.py <forms dir> <opt sweep dir or -> <bench dir>      -> <bench>/<hash>.<n>.dxil and <bench>/index.json"""
import sys,os,glob,json,shutil,collections as C
O,P,B=sys.argv[1:4]; W='@WORK@/GTA6/PrivateBuildV8/bin/direct/wide-nospill/'; sys.path.insert(0,'@WORK@/GTA6/PrivateBuildV8/prs/ports/scripts/improve/direct')
import regs; f,R=regs.rows('@WORK@/GTA6/PrivateBuildV8/bin/direct/v7k.pack'); shutil.rmtree(B,ignore_errors=True); os.makedirs(B); I={}; D=C.defaultdict(dict); skipped=[]
def was(h):
    p=W+h+'.compute.dxil'
    if os.path.exists(p): return open(p,'rb').read(),(open(p[:-5]+'.bindings','rb').read() if os.path.exists(p[:-5]+'.bindings') else None)
    r=R[(int(h,16),3,0)]; f.seek(r[0]); d=f.read(r[2]); return regs.code(f,r),d
for d in sorted(glob.glob(O+'/raw/*')):
    for p in glob.glob(d+'/*.compute.dxil'): D[os.path.basename(p)[:16]].setdefault(open(p,'rb').read(),[]).append((os.path.basename(d),p))
if P!='-':
    for p in glob.glob(P+'/*.dxil'):
        h,t=os.path.basename(p).split('.')[:2]
        if t!='pack' and os.path.getsize(p): D[h].setdefault(open(p,'rb').read(),[]).append(('opt-'+t,p))
slots=[n for n in range(1,400) if n%4]
for h,v in D.items():
    b0,d0=was(h); k=0
    for b,t in v.items():
        if b==b0: continue
        bp=t[0][1][:-5]+'.bindings'
        if not t[0][0].startswith('opt') and d0 and open(bp,'rb').read()!=d0: skipped.append((h,t[0][0])); continue
        n=slots[k]; k+=1; open(f'{B}/{h}.{n}.dxil','wb').write(b); I[f'{h}.{n}']=[x[0] for x in t]
json.dump(I,open(B+'/index.json','w')); c=C.Counter(x.split('.')[0] for x in I); print(len(c),'programs,',len(I),'forms, at the most',max(c.values()),'each,',max(int(x.split('.')[1]) for x in I)+1,'turns;',len(skipped),'with other bindings left out',skipped[:3])
