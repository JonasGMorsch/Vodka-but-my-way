"""Inclusive CPU by our functions, ms a frame, from a stack dump. (12/24)   usage: py -3.11 -I inclusive.py <dump> <fps> <rows> [only-under substring]"""
import sys,re,collections as C
p,fps,rows=sys.argv[1],float(sys.argv[2]),int(sys.argv[3]); only=sys.argv[4] if len(sys.argv)>4 else None
I=C.Counter(); L=C.Counter(); cur=None; st=[]; t0=t1=None; n=0
def flush():
    global n
    if not cur or not st: return
    s=set(x for x in st if x.startswith('larp-134')) 
    if only and not any(only in x for x in s): return
    n+=1; L[st[0]]+=1
    for x in s: I[x]+=1
for l in open(p,encoding='utf-8',errors='replace'):
    s=l.lstrip()
    if s.startswith('SampledProfile,'):
        flush(); st=[]; q=[x.strip() for x in s.split(',')]
        if q[1].isdigit(): t1=int(q[1]); t0=t0 or t1
        ts=q[1]; cur=q[3] if 'larp-134-v6' in q[2] else None
    elif cur and s.startswith('Stack,'):
        q=s.split(',',5)
        if q[1].strip()==ts and q[2].strip()==cur: st.append(q[5].strip())
flush(); f=1/((t1-t0)/1e6*fps); print('%.1f ms'%(n*f))
k=0
for x,v in I.most_common(4000):
    x2=x.replace('larp-134-v6.exe!','')
    if re.match(r'(std|core|alloc|windows|hashbrown)::',x2): continue
    print('%6.2f self %5.2f  %s'%(v*f,L[x]*f,x2[:110])); k+=1
    if k>=rows: break
