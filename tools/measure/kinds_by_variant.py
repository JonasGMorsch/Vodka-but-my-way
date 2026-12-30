"""12/27: the card's time by kind of work in the reports of a session's log, by what a live switch said. usage: kinds_by_variant.py <log> <switch> [kinds=18]"""
import re,sys,collections as C
V=None; S=C.defaultdict(C.Counter); n=C.Counter(); wait=0; q=C.defaultdict(C.Counter); NM={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}; Z=C.defaultdict(C.Counter)
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    m=re.search(re.escape(sys.argv[2])+r'\W+(?:is |says |=|now )*"?(\d)',l)
    if m and m[1]!=V: V=m[1]; wait=2; continue
    if "the card's time per frame over" not in l or V is None: continue
    if wait: wait-=1; continue
    m=re.search(r'graphics queue worked ([\d.]+) ms of ([\d.]+)',l)
    if not m or not 20<float(m[2])<60: continue
    n[V]+=1; g,_,c=l.partition('; the compute queue worked'); q[V]['graphics']+=float(m[1]); m=re.match(r' ([\d.]+)',c); q[V]['compute']+=float(m[1]) if m else 0
    for w,t in (('G',g),('C',c)):
        for ms,x,k in re.findall(r'\| ([\d.]+) ms \(([\d.]+)x\) ([^|;]+)',t):
            k=k.strip(); k=re.sub(r'tex\d+','tex',k); S[V][w,k]+=float(ms); Z[V][w,k]+=float(x)
print(dict(n)); A,B=sorted(n)[:2]
for x in q[A]: print(x,'%s: %.2f, %s: %.2f'%(A,q[A][x]/n[A],B,q[B][x]/n[B]))
d=lambda k:S[B][k]/n[B]-S[A][k]/n[A]; K=set(S[A])|set(S[B])
for k in sorted(K,key=lambda k:-abs(d(k)))[:int(sys.argv[3]) if len(sys.argv)>3 else 18]: print('  %+.2f ms (%.2f -> %.2f; %.1fx -> %.1fx) %s %s %s'%(d(k),S[A][k]/n[A],S[B][k]/n[B],Z[A][k]/n[A],Z[B][k]/n[B],k[0],k[1][:70],NM.get(k[1][3:19],'')[:50]))
