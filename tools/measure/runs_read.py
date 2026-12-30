"""Joined draws by a live switch: what each window of frames added. usage: runs_read.py <run> <live log>"""
import re,sys,bisect,collections as C
sec=lambda s:(lambda h,m,x:int(h)*3600+int(m)*60+float(x))(*s.split(':'))
W=[(sec(a),b) for a,b in (l.split() for l in open(sys.argv[2]) if l.strip())]; T=[w[0] for w in W]; prev=None; S=C.defaultdict(C.Counter); n=C.Counter()
for l in open(sys.argv[1]+'/victory.log',encoding='utf8',errors='replace'):
    if 'mesh draws in' not in l: continue
    t=sec(l[11:26]); d={'draws':int(re.search(r'(\d+) mesh draws in',l)[1]),'calls':int(re.search(r'in (\d+) calls',l)[1]),'stretches':int(re.search(r'in (\d+) stretches',l)[1]),'not made yet':int(re.search(r'\((\d+) draws whose',l)[1])}
    for k,v in re.findall(r'(?:by: |, )([^,;(]+?) (\d+)(?=,|$|;|\n)',l[l.find('runs ended by'):]): d['end: '+k]=int(v)
    if prev:
        i=bisect.bisect_right(T,t)-1; j=bisect.bisect_right(T,prev[0]-.4)-1
        if i==j>=0: S[W[i][1]].update({k:d[k]-prev[1].get(k,0) for k in d}); n[W[i][1]]+=1
    prev=(t,d)
ks=sorted(n); print('per 30 frames -> a frame; windows',dict(n))
for k in max(S.values(),key=len): print('%-62s'%k,'  '.join('%s: %7.0f'%(x,S[x][k]/n[x]/30) for x in ks))
