base = open(r'@WORK@\victory-cache\scripts\launch_r73.ps1', encoding='utf-8').read()
runs = [
    (78, 'banked + wait-halving combo (SLEEP_ZERO3/JOIN1/ENSURE1/WIDESPIN100/ASIDE1/MFAST1/MLOCKS1/SUBFR2/SPARE1024)',
     {'VICTORY_SLEEP_ZERO': '3', 'VICTORY_JOIN_PARTS': '1', 'VICTORY_ENSURE_ONCE': '1',
      'VICTORY_WIDE_SPIN': '100', 'VICTORY_TEXTURE_ASIDE': '1', 'VICTORY_MIRROR_FAST': '1',
      'VICTORY_MADE_LOCKS': '1', 'VICTORY_SUBMIT_FRAMES': '2', 'VICTORY_SPARE_MB': '1024',
      'VICTORY_UPLOAD_POOL': '1'}),
    (79, 'R78 + POOL_SECTIONS=1 (page pool in place; watch commit for leak)',
     {'VICTORY_SLEEP_ZERO': '3', 'VICTORY_JOIN_PARTS': '1', 'VICTORY_ENSURE_ONCE': '1',
      'VICTORY_WIDE_SPIN': '100', 'VICTORY_TEXTURE_ASIDE': '1', 'VICTORY_MIRROR_FAST': '1',
      'VICTORY_MADE_LOCKS': '1', 'VICTORY_SUBMIT_FRAMES': '2', 'VICTORY_SPARE_MB': '1024',
      'VICTORY_UPLOAD_POOL': '1', 'VICTORY_POOL_SECTIONS': '1'}),
]
for n, label, extra in runs:
    s = base
    s = s.replace('# R73:', '# R%d:' % n)
    s = s.replace('RUN #73 start (BATCH=2 + wide-copies binary (smoke GATE))',
                  'RUN #%d start (%s)' % (n, label))
    s = s.replace('run73.', 'run%d.' % n)
    s = s.replace('RUN#73', 'RUN#%d' % n)
    for k, v in extra.items():
        if ("'%s'" % k) not in s:
            s = s.replace("'VICTORY_MAP_THREADS',", "'VICTORY_MAP_THREADS','%s'," % k)
        import re
        pat = re.compile(r"%s='[^']*'" % re.escape(k))
        if pat.search(s):
            s = pat.sub("%s='%s'" % (k, v), s)
        else:
            s = s.replace("VICTORY_CARD_STEPS='2'", "VICTORY_CARD_STEPS='2'; %s='%s'" % (k, v))
    open(r'@WORK@\victory-cache\scripts\launch_r%d.ps1' % n, 'w', encoding='utf-8').write(s)
    print('wrote', n, sorted(extra))
