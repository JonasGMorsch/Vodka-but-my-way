"""12/26: adds the group-memory limit to a census.json made without it. relimit.py <dir>"""
import json,sys,subprocess,re; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
P=sys.argv[1]+'/'; A=json.load(open(P+'census.json')); lim=0
for a in A:
    if 'v' not in a: continue
    n=subprocess.run([regs.RO,'--notes',P+a['h']+'.compute.dxil.bin'],capture_output=True,text=True).stdout; m=re.search(r'\.lds_size:\s*(\d+)',n); l=int(m[1]) if m else 0; g=regs.group(P+a['h']+'.compute.dxil')
    w=regs.fit(a['v'],a['wave'])[0]; q=regs.lds_waves(l,g or a['wave'],a['wave']); a.update(lds=l,grp=g,byregs=w,bylds=q,waves=min(w,q),threads=min(w,q)*a['wave'])
    if q<16 and a['ms']>.03: print('%.3f %s w%d group %d lds %d: %d by registers, %d by group memory %s'%(a['ms'],a['h'],a['wave'],g,l,w,q,' '.join(regs.NAMES.get(a['h'],['?'])[1:]).strip()[:50]))
    if q<=w and q<16: lim+=a['ms']
json.dump(A,open(P+'census.json','w')); print('held by group memory, ms',round(lim,2),' held by registers, ms',round(sum(a['ms'] for a in A if 'v' in a and a['byregs']<min(16,a['bylds'])),2))
