import re
base = open(r'@WORK@\victory-cache\scripts\launch_r79.ps1', encoding='utf-8').read()
runs = [
    (81, 'R79 + VICTORY_OUTPUT=1280x720 (Series S window)', {'VICTORY_OUTPUT': '1280x720'}),
    (82, 'R81 + FRAME_INTERVAL_MS=16.667 (60fps unlock)', {'VICTORY_FRAME_INTERVAL_MS': '16.667'}),
]
for n, label, extra in runs:
    s = base
    s = s.replace('# R79:', '# R%d:' % n)
    s = s.replace('RUN #79 start (R78 + POOL_SECTIONS=1 (page pool in place; watch commit for leak))',
                  'RUN #%d start (%s)' % (n, label))
    s = s.replace('run79.', 'run%d.' % n)
    s = s.replace('RUN#79', 'RUN#%d' % n)
    for k, v in extra.items():
        if ("'%s'" % k) not in s:
            s = s.replace("'VICTORY_MAP_THREADS',", "'VICTORY_MAP_THREADS','%s'," % k)
        pat = re.compile(r"%s='[^']*'" % re.escape(k))
        if pat.search(s):
            s = pat.sub("%s='%s'" % (k, v), s)
        else:
            s = s.replace("VICTORY_CARD_STEPS='2'", "VICTORY_CARD_STEPS='2'; %s='%s'" % (k, v))
    open(r'@WORK@\victory-cache\scripts\launch_r%d.ps1' % n, 'w', encoding='utf-8').write(s)
    print('wrote', n, sorted(extra))
