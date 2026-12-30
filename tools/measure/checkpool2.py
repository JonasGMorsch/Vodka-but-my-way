import re
p = r'@WORK@\victory-cache\logs\runL1b.err'
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(p, encoding='utf-8', errors='replace').read())
for pat in ['page pool in place', 'pool:', 'pool ', '124', 'sections:']:
    hits = [l.strip() for l in txt.splitlines() if pat in l]
    print('== %s : %d' % (pat, len(hits)))
    for h in list(dict.fromkeys(hits))[:3]:
        print('   ', h[:300])
