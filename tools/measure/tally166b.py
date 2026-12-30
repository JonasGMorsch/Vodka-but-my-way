import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run166.err', encoding='utf-8', errors='replace').read())
for l in txt.splitlines():
    if 'slots mirrored per frame' in l and '89124' in l:
        print(l.strip())
        break
