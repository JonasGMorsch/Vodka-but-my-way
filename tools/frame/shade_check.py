"""A frame written down with LARP_PC_SHADOWS_BESIDE=1: did the lists run in the new order, and does anything that ran out of the engine's order, or beside something, share
a byte or a texture with it? The engine's order is that of the lists' numbers only within a context, so it is told by what they are. usage: shade_check.py <f-n-list.txt>"""
import sys,re,swap
f=sys.argv[1]; raw=open(f,encoding='utf8',errors='replace').read(); ran=raw.split('\n',1)[0].split()[1:]; L=swap.load(f); print(len(ran),'lists')
has=lambda i,*n: any(c[0].startswith(n) for c in L[i])
shadows=[i for i in range(len(L)) if any('ParaboloidShadows' in c[0] for c in L[i])]
surf0=next((i for i in range(len(L)) if has(i,'CS_ClearScreenTilesArgs')),None)
light=[i for i in range(len(L)) if ran[i][0]=='c' and has(i,'CS_WaterTransmittance','CS_RaytraceVBuffer','CS_Primary_','CS_ScreenProbes_')]
print('surfaces finished in',surf0,'| shadow maps',shadows,'| lighting beside',light,[len(L[i]) for i in light])
ok=surf0 is not None and shadows and light and surf0<min(shadows) and min(light)<min(shadows)
print('NEW ORDER' if ok else 'NOT THE NEW ORDER')
if ok:
    end=next(i for i in range(max(light)+1,len(L)) if i>max(shadows) and ran[i][0]!='c' and not any('ParaboloidShadows' in c[0] for c in L[i]) and not has(i,'PuddleDetectCS') and not all(c[0].startswith(('clear t','ms=8d85','vs=f9d0')) for c in L[i]))
    held=[i for i in range(min(shadows),end) if ran[i][0]!='c']; over=[i for i in range(max(0,surf0-3),min(shadows)) if ran[i][0]!='c' and i not in light]
    X=[c for i in held for c in L[i]]; bad=0
    for n,l in (('what overtook them',over),('the lighting beside them',light)):
        o=swap.report(X,[c for i in l for c in L[i]]); bad+=len(o); print('shadow maps and what stayed behind them',held,'against',n,l,': clashes',len(o))
        for k,v in o.most_common(12): print('   ',v,k)
    print('CLEAN' if not bad else 'CLASHES (order within the finished surfaces and their particles counts here too: look)')
