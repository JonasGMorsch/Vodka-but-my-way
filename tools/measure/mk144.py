import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r143.ps1',
            r'@WORK@\victory-cache\scripts\launch_r144.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r144.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run143', 'run144').replace('RUN#143', 'RUN#144')
d = d.replace('RUN #143 start (PORT_BUFFERS=1 banked repeat (median cement))',
              'RUN #144 start (RESIDENCY default-off + POOL_SMALL default-off; kill=VICTORY_RESIDENCY=1)')
open(p, 'w', encoding='utf-8').write(d)
for l in d.splitlines():
    if 'RUN #144' in l or ('usageloop' in l and 'run14' in l):
        print(l.strip())
