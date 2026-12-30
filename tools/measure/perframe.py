import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run171.err', encoding='utf-8', errors='replace').read())
kinds = {}
for l in txt.splitlines():
    if 'per frame' in l:
        k = l.strip()[:70]
        kinds[k] = kinds.get(k, 0) + 1
for k, v in sorted(kinds.items(), key=lambda x: -x[1]):
    print(v, k)
