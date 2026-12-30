"""12/27: calls and changes of pipeline left if only draws with one set of depth/stencil rules, one behind the other and at most N of them, are sorted by pipeline (and joined when all else is the same too).
Rules that several created pipelines share a pair of programs for are taken as one kind each (a guess: the listing does not say which was used). usage: sort_window.py <list.txt> <*.pipelines>"""
import sys,io,contextlib,collections as C
src=open('pass_rules.py',encoding='utf8').read().split('D=C.OrderedDict()')[0]; exec(src)
A=sys.argv; sys.argv=[A[0],A[1]]; s2=open('run_sort.py',encoding='utf8').read().split('T=C.defaultdict')[0]
P2=P; exec(s2); P=P2
def rule(p):
    v=P.get(p); 
    if not v: return ('?',),False
    ok=all('writes' in d and ('test >=' in d or 'test <=' in d) and ('always' in st or st=='-') and 'blends' not in bl and 'a2c' not in bl for d,st,bl in v if 'stencil =' not in st)
    return tuple(sorted({(d,st,bl) for d,st,bl in v if 'stencil =' not in st})),ok
def play(s,N):
    out=[];w=[];k=None
    def flush():
        nonlocal w
        w.sort(key=lambda x:(x[0],)); out.extend(w); w=[]
    for x in s:
        r,ok=rule(x[0])
        if not ok: flush(); out.append(x); k=None; continue
        if r!=k or len(w)>=N: flush()
        k=r; w.append(x)
    flush(); return out
for c,sel in (('6 targets',lambda t:t>=5),('1-4 targets',lambda t:0<t<5),('depth only',lambda t:t==0)):
    ss=[s for s in S if sel(s[0][2])]; base=[runs_now(s) for s in ss]; print(f'{c}: {sum(map(len,ss))} draws; now {sum(map(len,base))} calls {sum(map(ch,base))} changes;  may move: {sum(rule(x[0])[1] for s in ss for x in s)}; different rules {len({rule(x[0])[0] for s in ss for x in s})}')
    for N in (16,32,64,128,256,4096):
        R=[runs_now(play(s,N)) for s in ss]; print(f'   at most {N:4}: {sum(map(len,R))} calls {sum(map(ch,R))} changes; short rows of draws (1-2) before a change: {sum(1 for r in R for i in range(1,len(r)) if r[i][0][0]!=r[i-1][0][0] and (i<2 or r[i-1][0][0]!=r[i-2][0][0] or i<3 or r[i-2][0][0]!=r[i-3][0][0]))}')
    print('   now short rows:',sum(1 for r in base for i in range(1,len(r)) if r[i][0][0]!=r[i-1][0][0] and (i<2 or r[i-1][0][0]!=r[i-2][0][0] or i<3 or r[i-2][0][0]!=r[i-3][0][0])))
