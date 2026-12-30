import re
for nn in ['run140', 'run141', 'run136', 'run139']:
    p = r'@WORK@\victory-cache\logs\%s.err' % nn
    try:
        d = open(p, encoding='utf-8', errors='replace').read()
    except Exception as e:
        print(nn, 'NO FILE', e)
        continue
    txt = re.sub(r'\x1b\[[0-9;]*m', '', d)
    twins = [l.strip() for l in txt.splitlines() if 'raw_twins' in l]
    cbv = [l.strip() for l in txt.splitlines() if 'port 5' in l or 'port_cbv' in l.lower()]
    print('=== %s: raw_twins lines=%d cbv lines=%d' % (nn, len(twins), len(cbv)))
    for l in twins[:2]:
        print('  TWIN:', l[:260])
    for l in cbv[:3]:
        print('  CBV:', l[:260])
