"""12/27: the code of programs of a pack as text. usage: show_ps.py <pack> <stage> <out folder> <hash>…"""
import sys,os,subprocess
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
DX='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'; f,r=regs.rows(sys.argv[1]); os.makedirs(sys.argv[3],exist_ok=True)
for h in sys.argv[4:]:
    k=(int(h,16),int(sys.argv[2]),0)
    if k not in r: print(h,'not there'); continue
    p='%s/%s.dxil'%(sys.argv[3],h); open(p,'wb').write(regs.code(open(sys.argv[1],'rb'),r[k])); t=subprocess.run([DX,'-dumpbin',p.replace('/','\\')],capture_output=True,text=True,errors='replace').stdout; open(p[:-4]+'ll','w').write(t); print(h,len(t.split('\n')),'lines')
