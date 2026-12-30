p = r'@WORK@\victory-cache\scripts\launch_r143.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('RUN #141 start', 'RUN #143 start')
d = d.replace('run141', 'run143')
d = d.replace('RUN#141', 'RUN#143')
open(p, 'w', encoding='utf-8').write(d)
for l in d.splitlines():
    if 'RUN #143' in l or 'usageloop' in l and 'run14' in l:
        print(l.strip())
