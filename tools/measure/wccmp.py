import re
for nn in ['run163', 'run168']:
    txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\%s.err' % nn, encoding='utf-8', errors='replace').read())
    wc = [l.strip() for l in txt.splitlines() if 'WC_BAR' in l and 'so far' in l]
    print('== %s WC_BAR lines: %d, last: %s' % (nn, len(wc), wc[-1][-100:] if wc else '-'))
    cen = [l.strip() for l in txt.splitlines() if 'memory census:' in l]
    print('   census lines:', len(cen))
    if cen:
        print('   last:', cen[-1][:400])
