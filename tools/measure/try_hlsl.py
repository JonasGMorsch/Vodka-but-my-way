"""12/26: registers of HLSL variants of a hand-written program. try_hlsl.py <file.hlsl> ..."""
import sys,subprocess;L=[]; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs,live_isa
for f in sys.argv[1:]:
    o=f.replace('.hlsl','.dxil'); r=subprocess.run([regs._ns['DXC'],'-nologo','-T','cs_6_6','-E','main','-HV','2021','-O3','-Qstrip_reflect',f,'-Fo',o],capture_output=True,text=True)
    if r.returncode: print(f,'DXC:',r.stderr[:900]); continue
    r=regs.compile(o,keep=True); L.append(1); print(f.split('/')[-1],{k:r.get(k) for k in('v','s','scr','isa','byregs','bylds','threads','why') if k in r},flush=True)
    if 'v' in r:
        I=live_isa.load(o+'.bin'); R,suc,live=live_isa.analyse(I); c=[bin(x).count('1') for x in live]; t=max(c); seen=[]
        for i in sorted(range(len(I)),key=lambda i:-c[i]):
            if any(abs(i-j)<60 for j in seen): continue
            seen.append(i)
            if len(seen)>3: break
            print('    #%d of %d: %d alive  %s'%(i,len(I),c[i],I[i][3].split('//')[0].strip()[:80]))
