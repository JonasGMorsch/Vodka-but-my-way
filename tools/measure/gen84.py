import re
base = open(r'@WORK@\victory-cache\scripts\launch_r81.ps1', encoding='utf-8').read()
s = base
s = s.replace('# R81:', '# R84:')
s = s.replace('RUN #81 start (R79 + VICTORY_OUTPUT=1280x720 (Series S window))',
              'RUN #84 start (R81 rerun: flake or systematic 720p crash?)')
s = s.replace('run81.', 'run84.')
s = s.replace('RUN#81', 'RUN#84')
open(r'@WORK@\victory-cache\scripts\launch_r84.ps1', 'w', encoding='utf-8').write(s)
print('wrote 84')
