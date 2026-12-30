"""CPU ms a frame by source line inside some of our functions (12/24). usage: py -3.11 -I top_lines.py <vodka.exe with pdb> <fps> <prof.txt> <rows> <func> [func ...]
A line = the outermost inlined frame in our crates, with the innermost function beside it."""
import sys,re,subprocess,collections as C
sys.path.insert(0,'@WORK@/victory-cache/scripts'); from top_fn import load,names
import pickle,os
exe,fps,prof,rows=sys.argv[1],float(sys.argv[2]),sys.argv[3],int(sys.argv[4]); want=sys.argv[5:]
pk=prof+'.pkl'
if os.path.exists(pk): A,N,base,s=pickle.load(open(pk,'rb'))
else: A,M,base,s=load(prof,'SampledProfile'); N=dict(zip(A,names([a-base for a in A],exe))); pickle.dump((A,N,base,s),open(pk,'wb'))
w=.25/(s*fps); fn=lambda a:re.sub(r'<.*','',re.sub(r'\(.*','',N[a])); K=[a for a in A if any(fn(a).endswith(f) for f in want)]
r=subprocess.run(['C:/Program Files/LLVM/bin/llvm-symbolizer.exe','--obj='+exe,'--relative-address','--functions=short'],input='\n'.join(hex(a-base) for a in K),capture_output=True,text=True,encoding='utf-8',errors='replace').stdout.split('\n\n')
sh=lambda f:re.sub(r'<.*','',f).split('::')[-1] if not f.startswith('core::ptr') else f[-24:]
for f in want:
    L=C.Counter(); I=C.Counter(); n=0
    for a,b in zip(K,r):
        x=[y for y in b.strip().split('\n') if y]; fr=list(zip(x[::2],x[1::2]))
        if not fr or not fn(a).endswith(f): continue
        n+=A[a]; own=[y for y in fr if 'crates' in y[1] or 'apps' in y[1]]; o=own[-1] if own else fr[-1]; i=own[0] if own else fr[0]
        z=lambda y: re.sub(r'.*[\\/]','',y[1]).rsplit(':',1)[0]
        L['%-20s <- %-22s %s'%(z(o),z(i),sh(i[0]))]+=A[a]; I[' / '.join(sh(y[0]) for y in reversed(own[:-1][-2:])) or '(itself)']+=A[a]
    print('\n### %s %.2f ms'%(f,n*w)); print('  inlined parts:',', '.join('%s %.2f'%(k,c*w) for k,c in I.most_common(14)))
    for k,c in L.most_common(rows): print('  %5.2f  %s'%(c*w,k))
