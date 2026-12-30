import re
txt=open(r'@WORK@\victory-cache\logs\run188.err',encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
n=0
for l in txt.splitlines():
    if 'textures picked by index, the queue' in l and n<3:
        print(l.strip()[:1500])
        print()
        n+=1
