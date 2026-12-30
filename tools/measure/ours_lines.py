"""Our exe's samples (miss_at_flight.ps1 dumper text) by function and source line (12/23).
usage: py -3.11 -I ours_lines.py <dumper text> <vodka.exe with its pdb beside it>"""
import sys,subprocess,collections as C,re
P='larp-134-v6.exe ('; at=C.Counter(); base=None; tot=0
for l in open(sys.argv[1],errors='replace'):
    s=l.lstrip()
    if s.startswith('PmcInterrupt,') and P in s:
        tot+=1; p=[x.strip() for x in s.split(',')]
        if p[6].startswith('larp-134-v6.exe!'): at[int(p[4],16)]+=1
    elif s.startswith('I-DCStart,') and P in s and s.rstrip().endswith('\\bin\\larp-134-v6.exe"'): base=int(s.split(',')[3],16)
A=list(at); q='\n'.join('%#x'%(a-base) for a in A)
o=subprocess.run([r'C:\Program Files\LLVM\bin\llvm-symbolizer.exe','--obj='+sys.argv[2],'--relative-address','--functions=short'],input=q,capture_output=True,text=True).stdout
B=o.split('\n\n'); F=C.Counter(); L=C.Counter(); T=C.Counter(); n=sum(at.values())
sh=lambda f: re.sub(r'<.*','',f).replace('larp_gpu::','')
for a,b in zip(A,B):
    r=[x for x in b.strip().split('\n') if x]; fr=list(zip(r[::2],r[1::2])); c=at[a]
    if not fr: continue
    F[sh(fr[-1][0])]+=c
    mine=next((x for x in fr if 'crates' in x[1] or 'apps' in x[1]),fr[0]); w=re.sub(r'.*[\\/]','',mine[1]).rsplit(':',1)[0]
    L[(sh(fr[-1][0]),w,sh(fr[0][0]))]+=c
print('ours: %d of %d samples'%(n,tot))
for f,c in F.most_common(40): print('%5.2f%% %s'%(100*c/tot,f))
print()
for (f,w,i),c in L.most_common(70): print('%5.2f%% %-28s in %-38s (%s)'%(100*c/tot,w,f[-38:],i[-34:]))
