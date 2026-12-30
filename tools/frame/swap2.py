"""Like swap.py, looser about what counts as a clash. It missed a real one on 12/29: same_data.py is the check that counts."""
import sys,swap,collections as C,re
L=swap.load(sys.argv[1]); mask=next(i for i,l in enumerate(L) for c in l if c[0].startswith('CS_ShadowRenderTiledCascades'))
gfx=lambda c: c[4] or c[0].startswith(('vs=','ms=','clear t'))
cutL=next(k for k,c in enumerate(L[mask]) if gfx(c)); M=L[mask-2]
t=next((k for k,c in enumerate(M) if c[0].startswith('clear t') and len([x for x in c[1] if 'w' in c[1][x]])==3 and k>len(M)-15),len(M))
par=[i for i,l in enumerate(L) if any('Paraboloid' in c[0] and 'BatchCull' in c[0] for c in l)]
print('paraboloid culls in',par,'mask',mask,'tail from',t,'of',len(M),'light prefix',cutL)
s0=par[0]; s1=mask-5
e=next((k for k in range(t+1,len(M)) if not(M[k][4] and M[k][0].startswith(('ms=','vs=')) and 'w' in M[k][1].get(next(x for x in M[t][1]),''))),t) if t<len(M) else t
S=[c for i in range(s0,s1+1) for c in L[i]]; tail=M[t:e]; jump=L[mask-4]+L[mask-3]+M[:t]; rest=M[e:]; print('particle pass',[c[0][:26] for c in tail],'| behind it',[c[0][:26] for c in rest]); light=L[mask-1]+L[mask][:cutL]
for n,X,Y in (('shadows against what goes before them',S,jump+rest),('particle pass against what goes before it that was behind',tail,rest),('held against light',S+tail,light)):
    o=swap.report(X,Y); print('==',n,len(X),len(Y),'clashes',len(o)); [print('   ',v,k) for k,v in o.most_common(8)]
print('last held list',s1,C.Counter(re.sub(r' .*','',c[0])[:40] for c in L[s1]).most_common(12))
print('light needs jump:',len(swap.report(jump,light)),'| copies in light',[c[0][:50] for c in light if 'copy' in c[0]])
