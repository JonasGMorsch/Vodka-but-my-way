"""Samples of bin\\miss_at_flight.ps1 in our own exe, by function (inlined code counted where it was written) and by source line (12/24).
usage: py -3.11 -I miss_ours.py <dumper text> <exe beside its pdb>"""
import sys,subprocess,collections as C,re
P='larp-134-v6.exe ('; at=C.Counter(); n=0; base=None
for l in open(sys.argv[1],errors='replace'):
    s=l.lstrip()
    if s.startswith('PmcInterrupt,') and P in s:
        n+=1; p=[x.strip() for x in s.split(',')]
        if p[6].startswith('larp-134-v6.exe'): at[int(p[4],16)]+=1
    elif s.startswith(('I-DCStart,','I-Start,')) and P in s and 'larp-134-v6.exe"' in s: base=int([x.strip() for x in s.split(',')][3],16)
A=sorted(at); T=subprocess.run([r'C:\Program Files\LLVM\bin\llvm-symbolizer.exe','--obj='+sys.argv[2],'--relative-address','--functions=short'],input='\n'.join(hex(a-base) for a in A)+'\n',capture_output=True,text=True).stdout.split('\n\n')
F=C.Counter(); O=C.Counter(); L=C.Counter()
for a,b in zip(A,T):
    q=b.strip().split('\n')
    if len(q)<2: F['?']+=at[a]; continue
    sh=lambda f: re.sub(r'<impl [^>]*>','',f)[-70:]
    ln=re.sub(r':\d+$','',q[1]).replace('\\','/').split('/')[-3:]
    F[sh(q[0])]+=at[a]; O[sh(q[-2])]+=at[a]; L['/'.join(ln)+'  '+sh(q[0])[-40:]]+=at[a]
print('ours %.1f%% of %d; base %x'%(100*sum(at.values())/n,n,base))
for t,c,k in(('by outer function',O,36),('by written function',F,30),('by line',L,60)):
    print('==',t)
    for f,v in c.most_common(k): print('  %5.2f%% %s'%(100*v/n,f))
