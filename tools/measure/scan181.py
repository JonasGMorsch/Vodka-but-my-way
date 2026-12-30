import re
txt=open(r'@WORK@\victory-cache\logs\run181.err',encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
hits=[l.strip() for l in txt.splitlines() if 'fps,' in l and 'preparing:' in l]
print('frame lines:', len(hits))
for h in hits[-2:]:
    print(h[:700])
    print()
