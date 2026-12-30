import re
base = open(r'@WORK@\victory-cache\scripts\launch_r89.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R89:', '# R90:')
s = s.replace('RUN #89 start (BANKED: pool+combo+720p+60fps on best-fit binary — the unlock standard)',
              'RUN #90 start (banked + paper fix: clear FinalGather backlight)')
s = s.replace('run89.', 'run90.')
s = s.replace('RUN#89', 'RUN#90')
open(r'@WORK@\victory-cache\scripts\launch_r90.ps1', 'w', encoding='utf-8').write(s)
print('wrote 90')
