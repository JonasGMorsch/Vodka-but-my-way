import sys,swap,re
L=swap.load(sys.argv[1]); mask=next(i for i,l in enumerate(L) for c in l if c[0].startswith('CS_ShadowRenderTiledCascades'))
for i in range(mask-3,mask+1):
    l=L[i]
    print(i,len(l),'first:',[c[0][:36] for c in l[:4]],'graphics at',[(k,c[0][:30]) for k,c in enumerate(l) if c[4] or c[0].startswith(('vs=','ms=','clear t'))][-6:] if i>=mask-1 else '')
i=mask-2; l=L[i]
for k,c in enumerate(l):
    if any(t in c[1] for t in ('tex226','tex231','tex238')) or c[0].startswith('vs=f9d0'): print('  M',k,'of',len(l),c[0][:60],dict((t,''.join(m)) for t,m in list(c[1].items())[:6]))
l=L[mask]
for k,c in enumerate(l[:24]): print('   ',k,c[0][:50],end=';')
print()
