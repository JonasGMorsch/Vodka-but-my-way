import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r144.ps1',
            r'@WORK@\victory-cache\scripts\launch_r146.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r146.ps1'
d = open(p, encoding='utf-8').read()
assert 'run144' in d
d = d.replace('run144', 'run146').replace('RUN#144', 'RUN#146')
d = d.replace('RUN #144 start (RESIDENCY default-off + POOL_SMALL default-off; kill=VICTORY_RESIDENCY=1)',
              'RUN #146 start (QUEUE2=3 both lanes ON; kill=unset VICTORY_QUEUE2)')
if "'VICTORY_QUEUE2'" not in d:
    d = d.replace("'VICTORY_PORT_BUFFERS',", "'VICTORY_PORT_BUFFERS','VICTORY_QUEUE2',")
import re
m = re.search(r"VICTORY_PORT_BUFFERS='1';?", d)
print('port_buffers env:', m.group(0) if m else 'NOT FOUND')
if m and 'VICTORY_QUEUE2=' not in d:
    d = d.replace(m.group(0), m.group(0) + " VICTORY_QUEUE2='3';")
open(p, 'w', encoding='utf-8').write(d)
for l in d.splitlines():
    if 'RUN #146' in l or 'QUEUE2' in l:
        print(l.strip()[:160])
