import re
base = open(r'@WORK@\victory-cache\scripts\launch_r79.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R79:', '# R87:')
s = s.replace('RUN #79 start (R78 + POOL_SECTIONS=1 (page pool in place; watch commit for leak))',
              'RUN #87 start (R79 + SPARE_MB=2048: cover the pooled working set)')
s = s.replace('run79.', 'run87.')
s = s.replace('RUN#79', 'RUN#87')
s = s.replace("VICTORY_SPARE_MB='1024'", "VICTORY_SPARE_MB='2048'")
open(r'@WORK@\victory-cache\scripts\launch_r87.ps1', 'w', encoding='utf-8').write(s)
print('wrote 87')
