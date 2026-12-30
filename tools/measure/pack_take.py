"""12/27: takes programs out of a pack of the renderer's and writes them as text too. usage: pack_take.py <pack> <folder> <hash>…"""
import sys,os,subprocess; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
DX='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'
f,r=regs.rows(sys.argv[1]); O=sys.argv[2]; os.makedirs(O,exist_ok=True)
for h in sys.argv[3:]:
    for k in [k for k in r if k[0]==int(h,16)]:
        c=regs.code(f,r[k]); p='%s/%s.%s'%(O,h,'.'.join(map(str,k[1:]))); open(p+'.dxil','wb').write(c)
        t=subprocess.run([DX,'-dumpbin',p.replace('/','\\')+'.dxil'],capture_output=True,text=True,errors='replace').stdout; open(p+'.ll','w',encoding='utf8').write(t); print(p,len(c),t.count('\n'),'lines')
