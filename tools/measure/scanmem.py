import re
txt=open(r'@WORK@\victory-cache\logs\run188.err',encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
for l in txt.splitlines():
    if 'memory by site' in l or 'video memory as the system counts it' in l:
        print(l.strip()[:900])
        print()
