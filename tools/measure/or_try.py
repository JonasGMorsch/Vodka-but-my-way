import sys,subprocess,os,json; sys.path.insert(0,'scripts'); import regs,or_loop,dxasm
P='@WORK@/victory-cache/rga/pack-v7g/'; A={a['h']:a for a in json.load(open(P+'census.json'))}
for h in sys.argv[1:]:
    t=subprocess.run([regs.DXC if hasattr(regs,'DXC') else 'C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe','-dumpbin',P+h+'.compute.dxil'],capture_output=True).stdout.decode('utf-8','replace').replace('\r','')
    t,n=or_loop.change(t); open(P+h+'.or.ll','w').write(t)
    try: b=dxasm.sign(dxasm.assemble(t))
    except SystemExit as e: print(h,e); continue
    open(P+h+'.or.dxil','wb').write(b); a=A[h]; r=regs.compile(P+h+'.or.dxil'); print('%.3f %s %d ORs: v%d waves %d s%d isa %d -> %s'%(a['ms'],h,n,a['v'],a['waves'],a['s'],a['isa'],{k:r.get(k) for k in('v','waves','s','scr','isa','why') if k in r}),flush=True)
