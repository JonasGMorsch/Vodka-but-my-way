import re
txt=open(r'@WORK@\victory-cache\logs\run180.err',encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
for l in txt.splitlines():
    if 'preparing per frame, the submitting thread' in l:
        print(l.strip()[:800])
        break
for l in txt.splitlines():
    if 'copies per frame:' in l and 'submissions' in l:
        print(l.strip()[:700])
        break
for l in txt.splitlines():
    if 'submissions sent ahead per frame' in l:
        print(l.strip()[:400])
        break
print('---done---')
