"""12/26: the programs of a census that have waves to win, as the pack maker makes them now, against what they were. new_forms.py <mini.pack> <census.json> <out dir> [least ms]
Writes <out dir>/wins.choice (more waves or lanes at once, no scratch) and new.json; goes on where it was."""
import sys,os,json,subprocess; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
mini,cen,O=sys.argv[1:4]; least=float(sys.argv[4]) if len(sys.argv)>4 else 0; os.makedirs(O+'/dx',exist_ok=True)
MP='@WORK@/runners/vodka077v5/target-dev-build/release/make-pack.exe'; B='@WORK@/runners/hustler/run/own/pack/'
W=set(x[:16] for x in os.listdir(B+'v7/written') if x.endswith('.compute.dxil')); A=[a for a in json.load(open(cen)) if a['h'] not in W and a['ms']>=least and a.get('waves',0)<16]
CH=O+'/list.choice'; open(CH,'w').write(''.join(a['h']+' 3\n' for a in A)); out=O+'/new.pack'
if not os.path.exists(out):
    r=subprocess.run([MP,'--card','rdna2','--threads','2','--over',mini,'--choice',CH,'--without','depth_of_field,vignette',B+'from/created-shaders.bin',out],capture_output=True,text=True,env=dict(os.environ,RUST_LOG='warn'))
    if not os.path.exists(out): sys.exit((r.stdout+r.stderr)[-600:])
f,R=regs.rows(out); g,Q=regs.rows(mini); DB=O+'/new.json'; D=json.load(open(DB)) if os.path.exists(DB) else {}; won=lost=0; win=[]
for a in A:
    h=a['h']; k=next((k for k in R if k[0]==int(h,16) and k[1]==3),None)
    if not k: print(h,'not made'); continue
    b=regs.code(f,R[k]); old=regs.code(g,Q[k]) if k in Q else b''
    if h not in D:
        if b==old: D[h]=dict(same=1)
        else: p=f'{O}/dx/{h}.dxil'; open(p,'wb').write(b); D[h]=regs.compile(p)
        json.dump(D,open(DB,'w'))
    d=D[h]
    if 'v' not in d: print('%.3f %s %s'%(a['ms'],h,'unchanged' if d.get('same') else d.get('why'))); continue
    t='WON ' if d['threads']>a['threads'] and not d['scr'] else 'LOST' if d['threads']<a['threads'] or d['scr'] else '=   '
    if t=='WON ': win.append(h); won+=a['ms']
    if t=='LOST': lost+=a['ms']
    c=a.get('con'); print('%.3f %s %s w%d v%d %d -> w%d v%d %d lanes | console %s | code %d -> %d'%(a['ms'],h,t,a['wave'],a['v'],a['threads'],d['wave'],d['v'],d['threads'],c and regs.fit(c[1],c[0])[1],a.get('isa',0),d['isa']),flush=True)
open(O+'/wins.choice','w').write('# more lanes at once than in v7g (12/26)\n'+''.join(h+' 3\n' for h in win)); print('won %.3f ms in %d programs, lost %.3f ms'%(won,len(win),lost))
