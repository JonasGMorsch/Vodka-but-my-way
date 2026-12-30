import re
base = open(r'@WORK@\victory-cache\scripts\launch_r91.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R91:', '# R92:')
s = s.replace('RUN #91 start (banked + paper fix: clear FinalGather backlight)',
              'RUN #92 start (R91 + TRANSLUCENT_BACKLIGHT=1: old-behavior control for eyes/lamp)')
s = s.replace('run91.', 'run92.')
s = s.replace('RUN#91', 'RUN#92')
s = s.replace("'VICTORY_MAP_THREADS',", "'VICTORY_MAP_THREADS','VICTORY_TRANSLUCENT_BACKLIGHT',")
s = s.replace("VICTORY_CARD_STEPS='2'", "VICTORY_CARD_STEPS='2'; VICTORY_TRANSLUCENT_BACKLIGHT='1'")
open(r'@WORK@\victory-cache\scripts\launch_r92.ps1', 'w', encoding='utf-8').write(s)
print('wrote 92')
