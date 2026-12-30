import re
base = open(r'@WORK@\victory-cache\scripts\launch_r79.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R79:', '# R91:')
s = s.replace('RUN #79 start (R78 + POOL_SECTIONS=1 (page pool in place; watch commit for leak))',
              'RUN #91 start (banked + paper fix: clear FinalGather backlight)')
s = s.replace('run79.', 'run91.')
s = s.replace('RUN#79', 'RUN#91')
open(r'@WORK@\victory-cache\scripts\launch_r91.ps1', 'w', encoding='utf-8').write(s)
print('wrote 91')
