import re
base = open(r'@WORK@\victory-cache\scripts\launch_r73.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R73:', '# R83:')
s = s.replace('RUN #73 start (BATCH=2 + wide-copies binary (smoke GATE))',
              'RUN #83 start (banked + VICTORY_UPSCALE=title: is the purple paper OUR upscaler?)')
s = s.replace('run73.', 'run83.')
s = s.replace('RUN#73', 'RUN#83')
if "'VICTORY_UPSCALE'" not in s:
    s = s.replace("'VICTORY_MAP_THREADS',", "'VICTORY_MAP_THREADS','VICTORY_UPSCALE',")
pat = re.compile(r"VICTORY_UPSCALE='[^']*'")
if pat.search(s):
    s = pat.sub("VICTORY_UPSCALE='title'", s)
else:
    s = s.replace("VICTORY_CARD_STEPS='2'", "VICTORY_CARD_STEPS='2'; VICTORY_UPSCALE='title'")
open(r'@WORK@\victory-cache\scripts\launch_r83.ps1', 'w', encoding='utf-8').write(s)
print('wrote 83')
