import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r184.ps1',
            r'@WORK@\victory-cache\scripts\launch_r185.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r185.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run184', 'run185').replace('RUN#184', 'RUN#185')
d = d.replace('RUN #184 STAGED (VICTORY_MERGE_COMMIT=1: plans drive live traffic with assert tripwires)',
              'RUN #185 retry (VICTORY_MERGE_COMMIT=1: R184 crashed in boot/menu with no tripwire; isolating flake vs code)')
open(p, 'w', encoding='utf-8').write(d)
print('staged')
