"""12/27: the card's work by kind in a drive, usual and slow stretches, with the programs' names. usage: card_table.py <file of single frames> [kinds=26]"""
import sys,io,contextlib,re
K=int(sys.argv[2]) if len(sys.argv)>2 else 26; sys.argv=[sys.argv[0],sys.argv[1]]
with contextlib.redirect_stdout(io.StringIO()): exec(open('slow_fit.py',encoding='utf8').read())
NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('../shader-names.txt') if len(l.split())>2}
tg=mean(us); ts=mean(sl); full=lambda k:(lambda n:n+' '+NM.get(n[3:19],'') if n.startswith('cs=') else re.sub(r'draws  to \[(.*)\]',lambda m:'draws: %d targets%s'%(m[1].count(':Target'),', depth' if ':Depth' in m[1] else '')+' '+m[1][:26],n))(N.get(k[1:],'?'))
for q in '01':
    L=sorted((k for k in tg if k[0]==q),key=lambda k:-tg[k]); print('queue',q,'%.2f ms in %d kinds'%(sum(tg[k] for k in L),len(L)))
    for k in L[:K if q=='0' else 8]: print('  %5.2f  %+.2f  %s'%(tg[k],ts.get(k,0)-tg[k],full(k)[:88]))
g=[k for k in tg if k[0]=='0']; D=sum(tg[k] for k in g if 'draws' in N.get(k[1:],'')); Cc=sum(tg[k] for k in g if N.get(k[1:],'').startswith('cs=')); print('draws %.2f, dispatches %.2f, rest %.2f'%(D,Cc,sum(tg[k] for k in g)-D-Cc))
