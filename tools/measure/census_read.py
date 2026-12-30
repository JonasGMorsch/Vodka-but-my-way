"""12/29: which buffers are copied a frame, from CENSUS lines (LARP_PC_SENT_CENSUS=1) of a standing place. usage: census_read.py <victory.log> <frames between reports>"""
import re,sys,collections as C
n=int(sys.argv[2]); B=[]; cur=None
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    l=re.sub(r'\x1b\[[0-9;]*m','',l)
    if 'sent for buffers since' in l: cur=[]; B.append(cur)
    m=re.search(r'CENSUS (\S*) ([0-9a-f ]+) bind (\S+) flags (\S+) times (\d+) KiB (\d+) went (\d+) new (\d+) fine (\d+) first (\d+) reach (\d+) longest (\d+) nought (\d+) again (\d+)',l)
    if m and cur is not None: cur.append((m[1],m[2],m[3]+' '+m[4],*map(int,m.groups()[4:])))
B=B[len(B)//3:-2]; T=C.defaultdict(lambda:[0]*10)
for b in B:
    for r in b:
        for i in range(10): T[r[:3]][i]+=r[3+i]
F=n*len(B); print(len(B),'reports of',n,'frames; KiB a frame: whole, went, new by 256, new by 64, first here, nought, went before elsewhere'); S=[0]*7
for k,v in sorted(T.items(),key=lambda x:-x[1][2]):
    for i,j in enumerate((1,2,3,4,5,8,9)): S[i]+=v[j]/F
    if v[2]/F>=4: print('%-11s %-40s %-14s  %5.1f x  %7.1f %7.1f %7.1f %7.1f %7.1f %7.1f %7.1f'%(*k,v[0]/F,*[v[j]/F for j in(1,2,3,4,5,8,9)]))
print('all: '+' '.join('%.1f'%s for s in S))
