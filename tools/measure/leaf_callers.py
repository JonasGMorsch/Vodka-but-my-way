"""Callers of one function of ours, only for samples whose top frame is that function, ms a frame. (12/24)
usage: py -3.11 -I leaf_callers.py <dump> <fps> <rows> <substring> [more substrings]"""
import sys,re,collections as C
import os; N=int(os.environ.get('N','4')); p,fps,rows,W=sys.argv[1],float(sys.argv[2]),int(sys.argv[3]),sys.argv[4:]
B={w:C.Counter() for w in W}; cur=None; st=[]; t0=t1=None
def flush():
    if not cur or not st: return
    for w in W:
        if w in st[0]: B[w][' <- '.join(re.sub(r'^larp-134-v6.exe!|larp_gpu::','',x)[:70] for x in st[1:1+N])]+=1
for l in open(p,encoding='utf-8',errors='replace'):
    s=l.lstrip()
    if s.startswith('SampledProfile,'):
        flush(); st=[]; q=[x.strip() for x in s.split(',')]
        if q[1].isdigit(): t1=int(q[1]); t0=t0 or t1
        ts=q[1]; cur=q[3] if 'larp-134-v6' in q[2] else None
    elif cur and s.startswith('Stack,') and len(st)<6:
        q=s.split(',',5)
        if q[1].strip()==ts and q[2].strip()==cur: st.append(q[5].strip())
flush(); f=1/((t1-t0)/1e6*fps)
for w in W:
    print('%s %.2f ms a frame'%(w,sum(B[w].values())*f))
    for k,v in B[w].most_common(rows): print('  %5.2f  %s'%(v*f,k))
