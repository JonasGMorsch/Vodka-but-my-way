import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run166.err', encoding='utf-8', errors='replace').read())
for l in txt.splitlines():
    if 'slots mirrored per frame' in l:
        print(l.strip()[:600])
        break
print('--- compare: heap records / retire lines ---')
for pat in ['retire', 'keeping resources', 'unmaking stale']:
    hits = [l.strip()[:200] for l in txt.splitlines() if pat in l and 'per frame' in l]
    for h in list(dict.fromkeys(hits))[-1:]:
        print(' ', h[:200])
