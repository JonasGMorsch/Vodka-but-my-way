import collections as C
# S lines and handed-in times: which lists of a frame were handed over within the same moment
F=C.defaultdict(list)
for l in open('lists.txt'):
    if l[0]=='L':
        p=l.split()
        if p[2]=='0': F[int(p[1])].append((int(p[6]),int(p[5])))
fr=[f for f in sorted(F) if f>300][-400:-60]; pat=C.Counter()
for f in fr:
    g=sorted(F[f]); b=[]; last=None
    for i,(run,given) in enumerate(g):
        if last is None or abs(given-last)>150: b.append(i)
        last=given
    pat[len(g),tuple(b)]+=1
for k,v in pat.most_common(6): print(v,k)
