import re
base = open(r'@WORK@\victory-cache\scripts\launch_r73.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R73:', '# R85:')
s = s.replace('RUN #73 start (BATCH=2 + wide-copies binary (smoke GATE))',
              'RUN #85 start (pure RELAY=1 on new binary, no THIN: is relay-1 itself dead?)')
s = s.replace('run73.', 'run85.')
s = s.replace('RUN#73', 'RUN#85')
for k, v in {'VICTORY_RELAY': '1'}.items():
    if ("'%s'" % k) not in s:
        s = s.replace("'VICTORY_MAP_THREADS',", "'VICTORY_MAP_THREADS','%s'," % k)
    pat = re.compile(r"%s='[^']*'" % re.escape(k))
    if pat.search(s):
        s = pat.sub("%s='%s'" % (k, v), s)
    else:
        s = s.replace("VICTORY_CARD_STEPS='2'", "VICTORY_CARD_STEPS='2'; %s='%s'" % (k, v))
open(r'@WORK@\victory-cache\scripts\launch_r85.ps1', 'w', encoding='utf-8').write(s)
print('wrote 85')
