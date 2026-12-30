import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run145.err', encoding='utf-8', errors='replace').read())
kinds = {}
for l in txt.splitlines():
    if 'submit' in l and ('ms' in l or 'part' in l):
        kinds[l.strip()[:80]] = kinds.get(l.strip()[:80], 0) + 1
for k, v in sorted(kinds.items(), key=lambda x: -x[1])[:12]:
    print(v, k)
