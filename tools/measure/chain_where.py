"""The chain that decides the frame time, by whose code runs on it (12/25): title, ours (by function), Windows, driver.
usage: chain_where.py <pack.pkl> [rows]     (ms per real frame; frames = Present marks of larp-relay, see critical_path.py)"""
import sys,io,contextlib,collections,re,bisect
rows=int(sys.argv[2]) if len(sys.argv)>2 else 45; pk=sys.argv[1]
src=open(__file__.replace('chain_where.py','critical_path.py'),encoding='utf-8').read(); sys.argv=['critical_path.py',pk]
b=io.StringIO(); G={'__name__':'x'}
with contextlib.redirect_stdout(b): exec(compile(src,'critical_path.py','exec'),G)
print(b.getvalue().splitlines()[0]); SEG,F,st,N,run,smp=(G[k] for k in('SEG','F','st','N','run','smp')); grp=G['grp']
f=G["fr"]
def mod(n):
    m=n.split('!')[0]
    return 'title' if m.startswith('larp-image') else 'ours' if m.startswith('larp-134') else 'Windows' if m in G['SYS'] else 'driver' if m.startswith(('amdx','amdk')) else m[:22]
M=collections.Counter(); O=collections.Counter(); K=collections.Counter(); T=collections.Counter(); SH=collections.Counter()
for x,tid,w in SEG:
    short_=w<0; w=abs(w); v=st.get((x,tid))
    # A run too short for a sample is known by the stack it was switched in on, which begins in Windows: whose code waited there.
    if short_ and v: v=[i for i in v if mod(F[i])!='Windows'] or v
    m=mod(F[v[0]]) if v else 'no sample'
    if m.startswith('"Unknown'): m='title code'
    if short_: SH[m]+=w; m+=' (short runs)'
    M[m]+=w; T[(grp(tid) if not grp(tid).startswith(('game','Unknown')) else 'title threads',m)]+=w
    if v and not short_ and m in('ours','vcruntime140.dll','ntdll','Windows','D3D12Core.dll'):
        us=[G['short'](F[i]) for i in v if mod(F[i])=='ours'][:1]; O[(m,(G['short'](F[v[0]])+' < '+us[0]) if us and m!='ours' else G['short'](F[v[0]]))]+=w
print('ms walked a mark; on the chain by module:',', '.join('%s %.2f'%(k,v/f/1e3) for k,v in M.most_common(12)))
print('by thread and module:'); [print('  %6.2f  %-24s %s'%(v/f/1e3,*k)) for k,v in T.most_common(22)]
print('not the title\'s, by function:'); [print('  %6.3f  %-16s %s'%(v/f/1e3,*k)) for k,v in O.most_common(rows)]
R=collections.Counter()
for t,v in run.items(): R[grp(t)]+=sum(b-a for a,b in v)
print('running a mark, whole trace:',', '.join('%s %.1f'%(k,v/f/1e3) for k,v in R.most_common(14)),'| submit-ahead %.2f'%(R['larp-submit-ahead']/f/1e3))
