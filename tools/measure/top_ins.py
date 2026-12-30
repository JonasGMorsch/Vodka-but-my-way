"""Hot instructions of one of our functions, with disassembly around them (12/24). usage: py -3.11 -I top_ins.py <vodka.exe with pdb> <fps> <prof.txt> <func end> [rows=14] [context=6]
Samples land on the instruction AFTER the slow one."""
import sys,re,subprocess,collections as C,pickle,os
sys.path.insert(0,'@WORK@/victory-cache/scripts'); from top_fn import load,names
exe,fps,prof,want=sys.argv[1],float(sys.argv[2]),sys.argv[3],sys.argv[4]; rows=int(sys.argv[5]) if len(sys.argv)>5 else 14; ctx=int(sys.argv[6]) if len(sys.argv)>6 else 6
pk=prof+'.pkl'
if os.path.exists(pk): A,N,base,s=pickle.load(open(pk,'rb'))
else:
    A,M,base,s=load(prof,'SampledProfile'); K=list(A); N=dict(zip(K,names([a-base for a in K],exe))); pickle.dump((A,N,base,s),open(pk,'wb'))
w=.25/(s*fps); f={a-base:c for a,c in A.items() if re.sub(r'\(.*','',N[a]).endswith(want)}; print('%s %.2f ms at %d addresses'%(want,sum(f.values())*w,len(f)))
lo,hi=min(f),max(f)+16; o=subprocess.run(['C:/Program Files/LLVM/bin/llvm-objdump.exe','-d','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address=%#x'%(0x140000000+lo),'--stop-address=%#x'%(0x140000000+hi),exe],capture_output=True,text=True).stdout
D=[(int(m[1],16)-0x140000000,m[2].strip()) for m in re.finditer(r'^\s*([0-9a-f]+):\s+(.*)$',o,re.M)]; ix={a:i for i,(a,_) in enumerate(D)}
for a,c in sorted(f.items(),key=lambda x:-x[1])[:rows]:
    print('\n%.2f ms at %x'%(c*w,a)); i=ix.get(a)
    if i is None: continue
    for j in range(max(0,i-ctx),min(len(D),i+3)): print('   %s %5.2f %x  %s'%('>' if j==i else ' ',f.get(D[j][0],0)*w,D[j][0],re.sub(r'\s+',' ',D[j][1])[:110]))
