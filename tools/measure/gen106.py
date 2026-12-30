import re
p = r'@WORK@\victory-cache\scripts\launch_r104b.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run104b.', 'run106.')
d = d.replace('RUN #104b start (RETRY after harness kill; same cfg+bin)', 'RUN #106 start (RELAY-1 plus SKIP_FAULTING: faulting-skip unpark async? THIN=0 isolate)')
d = d.replace('RUN#104', 'RUN#106')
d = d.replace("VICTORY_RELAY='0'", "VICTORY_RELAY='1'")
open(r'@WORK@\victory-cache\scripts\launch_r106.ps1', 'w', encoding='utf-8').write(d)
print(re.findall(r"VICTORY_RELAY='(\d)'", d))
print('run106' in d)
