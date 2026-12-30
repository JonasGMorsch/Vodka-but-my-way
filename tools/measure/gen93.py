import re
base = open(r'@WORK@\victory-cache\scripts\launch_r92.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R92:', '# R93:')
s = s.replace('RUN #92 start (R91 + VICTORY_TRANSLUCENT_BACKLIGHT=1 (old-behavior control))',
              'RUN #93 start (banked + NEUTRAL_EYES=1: eye fix validation)')
s = s.replace('run92.', 'run93.')
s = s.replace('RUN#92', 'RUN#93')
s = s.replace("VICTORY_TRANSLUCENT_BACKLIGHT='1'", "VICTORY_TRANSLUCENT_BACKLIGHT='0'")
s = s.replace("'VICTORY_MAP_THREADS','VICTORY_TRANSLUCENT_BACKLIGHT',", "'VICTORY_MAP_THREADS','VICTORY_TRANSLUCENT_BACKLIGHT','VICTORY_NEUTRAL_EYES',")
s = s.replace("VICTORY_CARD_STEPS='2'", "VICTORY_CARD_STEPS='2'; VICTORY_NEUTRAL_EYES='1'")
open(r'@WORK@\victory-cache\scripts\launch_r93.ps1', 'w', encoding='utf-8').write(s)
print('wrote 93')
