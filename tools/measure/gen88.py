import re
base = open(r'@WORK@\victory-cache\scripts\launch_r79.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R79:', '# R88:')
s = s.replace('RUN #79 start (R78 + POOL_SECTIONS=1 (page pool in place; watch commit for leak))',
              'RUN #88 start (banked R79 config on best-fit binary: pool-hit smoke)')
s = s.replace('run79.', 'run88.')
s = s.replace('RUN#79', 'RUN#88')
open(r'@WORK@\victory-cache\scripts\launch_r88.ps1', 'w', encoding='utf-8').write(s)
print('wrote 88')
