import re
p = r'@WORK@\victory-cache\scripts\launch_r111.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run111.', 'run111b.')
d = d.replace('RUN #111 start (ports-binary smoke, relay-0, ports OFF: wiring no-op check)', 'RUN #111b start (smoke rerun: R111 stuck at menu 25min, flake or regression?)')
d = d.replace('RUN#111', 'RUN#111b')
open(r'@WORK@\victory-cache\scripts\launch_r111b.ps1', 'w', encoding='utf-8').write(d)
print('run111b' in d)
