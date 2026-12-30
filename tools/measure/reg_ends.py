"""12/26: the last registers of compiled programs: which are never used, whole-wave steps, scalar spills. reg_ends.py <file.bin> ..."""
import sys,re,collections; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import live_isa as L
for f in sys.argv[1:]:
    I=L.load(f); R,suc,live=L.analyse(I); us=collections.defaultdict(list)
    for i in range(len(I)):
        for v in set(R[i][0])|set(R[i][1]): us[v].append(i)
    n=max(us)+1; print(f.split('/')[-1],'top',n,'never used:',[v for v in range(n) if not us[v]],'peak',max(bin(x).count('1') for x in live))
    print('  dpp:',[(i,I[i][1],I[i][2][:30]) for i in range(len(I)) if 'dpp' in I[i][1]][:4],len([1 for x in I if 'dpp' in x[1]]))
    print('  scalar spills:',collections.Counter(I[i][2].split(',')[0] for i in range(len(I)) if 'writelane' in I[i][1]))
    for v in range(n-7,n): print('   v%d'%v,len(us[v]),us[v][:1],us[v][-1:],[I[i][1] for i in us[v]][:4])
