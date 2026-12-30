import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run172.err', encoding='utf-8', errors='replace').read())
hits = list(dict.fromkeys(l.strip()[:300] for l in txt.splitlines() if 'split' in l.lower() or 'stage:' in l.lower() or 'portion' in l.lower()))
print(len(hits))
for h in hits[:8]:
    print(' ', h)
