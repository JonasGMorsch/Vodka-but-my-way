import re
base = open(r'@WORK@\victory-cache\scripts\launch_r93.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R93:', '# R104:')
s = s.replace('RUN #93 start (banked + NEUTRAL_EYES=1: eye fix validation)',
              'RUN #104 start (banked + TIMELINE trace: per-thread cycles + present chain)')
s = s.replace('run93.', 'run104.')
s = s.replace('RUN#93', 'RUN#104')
for k, v in {'VICTORY_TIMELINE': r'@WORK@\victory-cache\timeline104', 'VICTORY_TIMELINE_FRAMES': '600'}.items():
    if ("'%s'" % k) not in s:
        s = s.replace("'VICTORY_MAP_THREADS',", "'VICTORY_MAP_THREADS','%s'," % k)
    pat = re.compile(r"%s='[^']*'" % re.escape(k))
    if pat.search(s):
        s = pat.sub("%s='%s'" % (k, v), s)
    else:
        s = s.replace("VICTORY_CARD_STEPS='2'", "VICTORY_CARD_STEPS='2'; %s='%s'" % (k, v))
open(r'@WORK@\victory-cache\scripts\launch_r104.ps1', 'w', encoding='utf-8').write(s)
print('wrote 104')
