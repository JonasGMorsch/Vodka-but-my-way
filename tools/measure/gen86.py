import re
base = open(r'@WORK@\victory-cache\scripts\launch_r79.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R79:', '# R86:')
s = s.replace('RUN #79 start (R78 + POOL_SECTIONS=1 (page pool in place; watch commit for leak))',
              'RUN #86 start (R79 + MADE_TALLY=1: who still allocates per frame?)')
s = s.replace('run79.', 'run86.')
s = s.replace('RUN#79', 'RUN#86')
s = s.replace("'VICTORY_MAP_THREADS',", "'VICTORY_MAP_THREADS','VICTORY_MADE_TALLY',")
s = s.replace("VICTORY_CARD_STEPS='2'", "VICTORY_CARD_STEPS='2'; VICTORY_MADE_TALLY='1'")
open(r'@WORK@\victory-cache\scripts\launch_r86.ps1', 'w', encoding='utf-8').write(s)
print('wrote 86')
