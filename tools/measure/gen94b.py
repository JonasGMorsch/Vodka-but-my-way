import re
# True banked = R89 env (combo+POOL+720p+60fps) + NEUTRAL_EYES=1 (R93 proven).
base = open(r'@WORK@\victory-cache\scripts\launch_r89.ps1', encoding='utf-8').read()
runs = {
    94: ('TRUE BANKED: unlock+pool+combo+eyes (new baseline)', {}),
    95: ('JOIN_PARTS=8 retest', {'VICTORY_JOIN_PARTS': '8'}),
    96: ('BURY_LAG=4', {'VICTORY_BURY_LAG': '4'}),
    97: ('BVH skip OFF control', {'VICTORY_BVH_INPUT_SKIP': '0'}),
    98: ('banked repeat (median)', {}),
    99: ('ASK_NORESET=1 retest', {'VICTORY_ASK_NORESET': '1'}),
    100: ('caps12 retest', {'VICTORY_LAND_THREADS': '12', 'VICTORY_WIDE_THREADS': '12', 'VICTORY_VIEW_THREADS': '12', 'VICTORY_UNDER_THREADS': '12'}),
    101: ('SUBMIT_FRAMES=1 (is 2 doing anything?)', {'VICTORY_SUBMIT_FRAMES': '1'}),
    102: ('banked repeat (median)', {}),
    103: ('banked repeat (median)', {}),
}
for n, (label, extra) in runs.items():
    s = base
    s = s.replace('# R89:', '# R%d:' % n)
    s = s.replace('RUN #89 start (BANKED: pool+combo+720p+60fps on best-fit binary — the unlock standard)',
                  'RUN #%d start (%s)' % (n, label))
    s = s.replace('run89.', 'run%d.' % n)
    s = s.replace('RUN#89', 'RUN#%d' % n)
    # add NEUTRAL_EYES to base for all
    extra = dict(extra)
    extra.setdefault('VICTORY_NEUTRAL_EYES', '1')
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
