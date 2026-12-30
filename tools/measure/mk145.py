import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r144.ps1',
            r'@WORK@\victory-cache\scripts\launch_r145.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r145.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run144', 'run145').replace('RUN#144', 'RUN#145')
d = d.replace('RUN #144 start (RESIDENCY default-off + POOL_SMALL default-off; kill=VICTORY_RESIDENCY=1)',
              'RUN #145 start (residency repeat for median)')
open(p, 'w', encoding='utf-8').write(d)
for l in d.splitlines():
    if 'RUN #145' in l:
        print(l.strip())
