import re
for nn in ['run170', 'run174']:
    txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\%s.err' % nn, encoding='utf-8', errors='replace').read())
    lines = list(dict.fromkeys(l.strip() for l in txt.splitlines() if "the card's clock per frame" in l))
    print('== %s (%d)' % (nn, len(lines)))
    if lines:
        print('  ', lines[-1][:400])
