"""12/27: how many calls and changes of pipeline are left if a mesh draw may join an earlier run of its kind instead of only the last one. From a listing (list.txt). A draw's kind: programs,
targets, and all its pixel program reads. A stretch ends at any other command, barrier or other targets. usage: run_sort.py <list.txt> [open runs looked back at, 0 = all]"""
import re,sys,collections as C
back=int(sys.argv[2]) if len(sys.argv)>2 else 0; CAP=16; RANK={'b':0,'r':1,'t':2,'u':3,'T':4,'U':5,'S':6}
S=[];cur=[];key=None;n=C.Counter()
def close():
    global cur
    if cur: S.append(cur); cur=[]
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    if not re.match(r'\d+\.\d+ ',l): continue
    m=re.search(r' TO \[([^\]]*)\]',l); w=l.split()
    if w[1]!='G' or ' mesh ' not in l or not m or 'LEFT OUT' in l: close(); key=None; n['other']+=1; continue
    g=lambda k:(re.search(r'\b%s=(\w+)'%k,l) or [0,'-'])[1]; head=l[:l.index(' TO [')]
    a=[x for x in l[l.index(']',l.index(' TO ['))+1:].split(' ARGS')[0].split(' COUNTS')[0].split() if re.match(r'[brtuTUS]\d+(\.\w+)?=',x)]
    k=next((i for i in range(1,len(a)) if RANK[a[i][0]]<RANK[a[i-1][0]]),len(a))
    if 'WAIT' in head or '>' in head.split('mesh')[1]: close(); n['barrier']+=1
    k2=(w[1:3][1],m[1])
    if key!=k2: close(); key=k2
    q=re.search(r'groups (\d+) triangles (\d+)',l); some=bool(q and (int(q[1]) or int(q[2]))); cur.append(((g('ms'),g('ps')),tuple(a[k:]),m[1].count(':Target'),some))
close()
def runs_now(s):
    R=[]
    for p,x,t,e in s:
        if R and R[-1][0]==(p,x) and R[-1][1]<CAP: R[-1][1]+=1; R[-1][2]|=e
        else: R.append([(p,x),1,e])
    return R
def runs_open(s):
    R=[];at={}
    for p,x,t,e in s:
        i=at.get((p,x))
        if i is not None and R[i][1]<CAP and (not back or len(R)-i<=back): R[i][1]+=1; R[i][2]|=e
        else: at[p,x]=len(R); R.append([(p,x),1,e])
    return R
ch=lambda R:sum(a[0][0]!=b[0][0] for a,b in zip(R,R[1:]))
def srt(R): return sorted(R,key=lambda r:r[0][0])
T=C.defaultdict(lambda:[0]*8)
for s in S:
    t=T['6 targets' if s[0][2]>=5 else '1-4 targets' if s[0][2] else 'depth only']; a,b=runs_now(s),runs_open(s); t[0]+=1; t[1]+=len(s); t[2]+=len(a); t[3]+=ch(a); t[4]+=len(b); t[5]+=ch(b); t[6]+=ch(srt(b)); t[7]+=ch(srt(a))
print(dict(n))
for k,t in T.items(): print(f'{k:12} {t[0]} stretches, {t[1]} draws | now {t[2]} calls, {t[3]} changes | joining earlier runs {t[4]} calls, {t[5]} changes | and calls sorted {t[6]} changes (only sorted: {t[7]})')
