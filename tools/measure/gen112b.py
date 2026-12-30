import re
p = r'@WORK@\victory-cache\scripts\launch_r112.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run112.', 'run112b.')
d = d.replace('RUN #112 start (relay-1 plus PORT_DESCRIPTORS=1: the 15ms test)', 'RUN #112b start (ports test retry, pad off: relay-1 plus PORT_DESCRIPTORS=1)')
d = d.replace('RUN#112', 'RUN#112b')
open(r'@WORK@\victory-cache\scripts\launch_r112b.ps1', 'w', encoding='utf-8').write(d)
print('run112b' in d)
