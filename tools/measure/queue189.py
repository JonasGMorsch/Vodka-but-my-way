import re
txt=open(r'@WORK@\victory-cache\logs\run189.err',encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
qs=[]
for l in txt.splitlines():
    if 'textures picked by index, the queue' in l:
        m=re.search(r'queue: (\d+) slots, (\d+) of them due.*?(\d+) waiting',l)
        if m: qs.append(tuple(map(int,m.groups())))
print('queue samples:',len(qs))
if qs:
    print('first:',qs[0])
    print('max slots:',max(q[0] for q in qs),'max waiting:',max(q[2] for q in qs))
    print('last 3:',qs[-3:])
# uploads/skipped per frame line tail
for l in txt.splitlines():
    if 'texture uploads:' in l and 'recorded' in l:
        last=l
print(last.strip()[:300] if 'last' in dir() else 'no upload line')
