import re
p = r'@WORK@\victory-cache\scripts\launch_r110.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run110.', 'run112.')
d = d.replace('RUN #110 start (WAIT_MS 2000->500)', 'RUN #112 start (relay-1 plus PORT_DESCRIPTORS=1: the 15ms test)')
d = d.replace('RUN#110', 'RUN#112')
if "'VICTORY_PORT_DESCRIPTORS'" not in d:
    d = d.replace("'VICTORY_BURY_LAG',", "'VICTORY_BURY_LAG','VICTORY_PORT_DESCRIPTORS',")
d = d.replace("VICTORY_BURY_LAG='4'", "VICTORY_BURY_LAG='4'; VICTORY_PORT_DESCRIPTORS='1'")
open(r'@WORK@\victory-cache\scripts\launch_r112.ps1', 'w', encoding='utf-8').write(d)
print(re.findall(r"VICTORY_PORT_DESCRIPTORS='(\d)'", d), re.findall(r"VICTORY_RELAY='(\d)'", d), 'run112' in d)
