import sys,os,re,collections,glob
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
A=collections.defaultdict(list)
for p in glob.glob(sys.argv[1]+'/said/*.txt'):
    for l in open(p):
        m=re.match(r'cs=(\w+) \| stage \S+ v (\d+) of \d+ s (\d+) spilled (\d+)',l)
        if m: A[m[1]].append((int(m[4]),int(m[2]),os.path.basename(p)[:-4]))
        else: A[l[3:19]].append((99999,0,l[20:120]))
for h,v in A.items():
    c=collections.Counter(x[0] for x in v); print(h,' '.join(regs.NAMES.get(h,['?']))[:60].strip(),'| console',regs.C.get(h+'.compute'),'| spills: settings',sorted(c.items())[:6]); print('     ',[x for x in sorted(v)[:5]])
