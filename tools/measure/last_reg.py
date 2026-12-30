"""12/26: programs whose last register lies just over a step: what uses it? Disassembles pack-v7g binaries (idle)."""
import json,re,subprocess,sys,collections
sys.path.insert(0,'scripts'); import regs
P='rga/pack-v7g/'; A=json.load(open(P+'census.json')); tot=0
DX='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'
for a in A:
    if 'waves' not in a or a['waves']>=16: continue
    g=8 if a['wave']==64 else 16; over=a['v']%g
    if not 1<=over<=2: continue
    h=a['h']; t=subprocess.run([regs.OD,'-d','--triple=amdgcn-amd-amdhsa','--mcpu=gfx1030',P+h+'.compute.dxil.bin'],capture_output=True,text=True).stdout.splitlines()
    top=a['v']-1; c=collections.Counter()
    for l in t:
        x=l.split('//')[0]
        for m in re.finditer(r'\bv(\d+)\b|\bv\[(\d+):(\d+)\]',x):
            lo,hi=(int(m[1]),)*2 if m[1] else (int(m[2]),int(m[3]))
            if lo<=top<=hi or (over==2 and lo<=top-1<=hi): c[x.split()[0]+(' dpp' if 'row_' in x or 'dpp' in x else '')]+=1; break
    d=subprocess.run([DX,'-dumpbin',P+h+'.compute.dxil'],capture_output=True,text=True).stdout
    w=collections.Counter(re.findall(r'@dx\.op\.(wave\w+|quad\w+)',d))-collections.Counter(re.findall(r'declare .*@dx\.op\.(wave\w+|quad\w+)',d))
    n,_=regs.fit(a['v']-over,a['wave']); tot+=a['ms']
    print('%.3f %s w%d v%d waves %d->%d | %s | %s'%(a['ms'],h,a['wave'],a['v'],a['waves'],n,dict(c.most_common(4)),dict(w)))
print('ms',round(tot,2))
