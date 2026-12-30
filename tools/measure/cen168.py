import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run168.err', encoding='utf-8', errors='replace').read())
for l in txt.splitlines():
    if 'memory census' in l:
        print(l.strip()[:900])
        print()
        break
pats = ['texture blocks', 'staging blocks', 'scratch', 'spare ', 'reserved', 'committed', 'mapped', 'title memory', 'pools', 'upload buffers']
found = {}
for l in txt.splitlines():
    for p in pats:
        if p in l and 'census' not in l:
            found.setdefault(p, []).append(l.strip()[:200])
for p, hs in found.items():
    print('== %s: %d e.g. %s' % (p, len(hs), list(dict.fromkeys(hs))[-1][:200] if hs else '-'))
