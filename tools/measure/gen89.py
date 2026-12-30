import re
base = open(r'@WORK@\victory-cache\scripts\launch_r82.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R82:', '# R89:')
s = s.replace('RUN #82 start (R81 + FRAME_INTERVAL_MS=16.667 (60fps unlock))',
              'RUN #89 start (BANKED: pool+combo+720p+60fps on best-fit binary — the unlock standard)')
s = s.replace('run82.', 'run89.')
s = s.replace('RUN#82', 'RUN#89')
open(r'@WORK@\victory-cache\scripts\launch_r89.ps1', 'w', encoding='utf-8').write(s)
print('wrote 89')
