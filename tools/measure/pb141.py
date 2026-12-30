import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run141.err', encoding='utf-8', errors='replace').read())
seen = []
for l in txt.splitlines():
    if 'renderer port 1' in l and ('above' in l or 'placed' in l or 'in place' in l):
        s = l.strip()
        if s not in seen:
            seen.append(s)
for s in seen[:6]:
    print(s[:280])
    print()
print('distinct:', len(seen))
