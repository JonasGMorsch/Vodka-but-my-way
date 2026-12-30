import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run145.err', encoding='utf-8', errors='replace').read())
for l in txt.splitlines():
    if 'preparing per frame' in l:
        print(l.strip())
        break
