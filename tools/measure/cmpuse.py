import re
for nn in ['runL1b', 'run144']:
    p = r'@WORK@\victory-cache\logs\%s.usage' % nn
    try:
        lines = [l for l in open(p, encoding='utf-8', errors='replace').read().splitlines() if not l.startswith('#')]
    except Exception as e:
        print(nn, 'NOFILE', e)
        continue
    print('=== %s samples=%d' % (nn, len(lines)))
    for l in lines[2:5]:
        print('  ', l[:300])
