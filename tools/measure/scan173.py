import re
txt=open(r'@WORK@\victory-cache\logs\run173.err',encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
for l in txt.splitlines():
    ll=l.lower()
    if ('refresh' in ll or 'copies' in ll or 'lists' in ll) and ('frame' in ll or 'per frame' in ll or 'preparing' in ll or 'submission' in ll):
        print(l.strip()[:700])
print('---done---')
