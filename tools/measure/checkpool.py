import re
for nn in ['runL1b', 'run141']:
    p = r'@WORK@\victory-cache\logs\%s.err' % nn
    try:
        d = open(p, encoding='utf-8', errors='replace').read()
    except Exception as e:
        print(nn, 'NOFILE', e)
        continue
    txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
    print('=== %s lines=%d' % (nn, len(txt.splitlines())))
    for pat in ['pool places', 'placed', 'pressure', 'SPARE', 'staging growth', 'allow_staging', 'deferred']:
        hits = [l.strip() for l in txt.splitlines() if pat in l]
        print('  %s: %d' % (pat, len(hits)))
        for h in list(dict.fromkeys(hits))[:2]:
            print('    ', h[:240])
