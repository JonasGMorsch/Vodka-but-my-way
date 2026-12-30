import re
p = r'@WORK@\victory-cache\scripts\launch_r106.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run106.', 'run108.')
d = d.replace('RUN #106 start (RELAY-1 plus SKIP_FAULTING: faulting-skip unpark async? THIN=0 isolate)', 'RUN #108 start (relay-1 plus RELAY_COPY=1: fetch on copy queue, copyback tax)')
d = d.replace('RUN#106', 'RUN#108')
d = d.replace("'VICTORY_RELAY','VICTORY_RELAY_COPY',", "'VICTORY_RELAY','VICTORY_RELAY_COPY',")
if "'VICTORY_RELAY_COPY'" not in d:
    d = d.replace("'VICTORY_RELAY',", "'VICTORY_RELAY','VICTORY_RELAY_COPY',")
d = d.replace("VICTORY_RELAY='1';", "VICTORY_RELAY='1'; VICTORY_RELAY_COPY='1';")
d = d.replace('$stable -ge 3', '$stable -ge 2')
open(r'@WORK@\victory-cache\scripts\launch_r108.ps1', 'w', encoding='utf-8').write(d)
print(re.findall(r"VICTORY_RELAY_COPY='(\d)'", d))
print([l.strip() for l in d.splitlines() if 'stable -ge' in l and 'if (' in l])
print('run108' in d)
