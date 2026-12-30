"""12/26: is a fix of another project in our trees? By its added code lines. fix_there.py <patch dir> <tree>... (patches: <hash>.patch)"""
import sys,os,glob,re
P=sys.argv[1]; T={}
for t in sys.argv[2:]:
    S=set()
    for top in('crates','apps'):
        for r,d,fs in os.walk(f'@WORK@/runners/{t}/{top}'):
            d[:]=[x for x in d if not x.startswith('target')]
            for f in fs:
                if f.endswith('.rs'): S|={x.strip() for x in open(os.path.join(r,f),encoding='utf8',errors='replace')}
    T[t]=S
for p in sorted(glob.glob(P+'/*.patch')):
    add=list(dict.fromkeys(l[1:].strip() for l in open(p,encoding='utf8',errors='replace') if l[0]=='+' and l[:3]!='+++')); add=[l for l in add if len(l)>28 and not l.startswith('//')]
    print(os.path.basename(p)[:-6],' '.join('%s %d/%d'%(t,sum(l in S for l in add),len(add)) for t,S in T.items()))
    for t,S in list(T.items())[:1]: print('     missing e.g.:',[l[:90] for l in add if l not in S][:3])
