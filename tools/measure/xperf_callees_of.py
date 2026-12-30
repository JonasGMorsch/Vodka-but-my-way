"""CPU ms per game frame under one function, by the function it had called (12/23), for threads named PREFIX.
usage: py -3.11 -I xperf_callees_of.py <dump> <thr.txt> <function suffix> <game frames> [thread prefix=larp-list]"""
import sys,collections
dump,thr,fn,fr=sys.argv[1:5]; fr=float(fr); pre=sys.argv[5] if len(sys.argv)>5 else 'larp-list'
W=set()
for l in open(thr,encoding='utf-8',errors='replace'):
    p=[x.strip() for x in l.split(',')]
    if p[-1].strip('"').startswith(pre): W.add(p[3])
C=collections.Counter(); D=collections.Counter(); n=0; cur=False; s=[]
def done():
    global n
    i=next((k for k,f in enumerate(s) if f.endswith(fn)),None)
    if i is None: return
    n+=1; C[s[i-1].split('!')[-1][:90] if i else '(itself)']+=1; D[' <- '.join(x.split('!')[-1][:50] for x in s[i+1:i+3])]+=1
with open(dump,encoding='utf-8',errors='replace') as fh:
    for l in fh:
        if 'Stack,' in l[:30]:
            if cur:
                p=l.split(',',5)
                if len(p)==6: s.append(p[5].strip())
        else:
            if cur: done()
            s=[]; cur='SampledProfile,' in l[:30] and l.split(',',5)[3].strip() in W
print('%s: %d samples = %.2f ms per game frame'%(fn,n,n/fr))
for k,c in C.most_common(14): print('  %.2f ms  %s'%(c/fr,k))
print('  called from:',[(k,'%.2f'%(c/fr)) for k,c in D.most_common(4)])
