import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\runL1b.err', encoding='utf-8', errors='replace').read())
for pat in ['bufs', 'in place', 'inplace', 'heap_buffers', 'buffers placed', 'placed 124', '124 buf']:
    hits = [l.strip() for l in txt.splitlines() if pat in l]
    print('== %s : %d' % (pat, len(hits)))
    for h in list(dict.fromkeys(hits))[:2]:
        print('   ', h[:300])
