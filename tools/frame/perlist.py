"""A written-down frame list by list: what is in it and its time on the card. usage: perlist.py <list> <victory.log>"""
import sys,io,contextlib,collections as C
exec(open('critical.py',encoding='utf8').read().split("show('all',path())")[0].split('"""',2)[2])
A=C.defaultdict(lambda:[0,0,C.Counter()])
for k in range(n):
    a=A[cmds[k][0]];a[0 if isd[k] else 1]+=w[k]
    a[2][cmds[k][1][:30]]+=w[k]
for i in sorted(A): print('%2d draws %.2f compute %.2f  %s'%(i,A[i][0],A[i][1],'; '.join('%s %.2f'%x for x in A[i][2].most_common(3))))
