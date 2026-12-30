import re
txt=open(r'@WORK@\victory-cache\logs\run180.err',encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
hits=[l.strip() for l in txt.splitlines() if 'preparing per frame' in l]
print('hits:', len(hits))
for h in hits[-3:]:
    print(h[:900])
    print()
hits2=[l.strip() for l in txt.splitlines() if 'copies per frame' in l]
print('copies hits:', len(hits2))
for h in hits2[-2:]:
    print(h[:700])
