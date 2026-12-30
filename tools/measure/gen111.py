import re
p = r'@WORK@\victory-cache\scripts\launch_r110.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run110.', 'run111.')
d = d.replace('RUN #110 start (WAIT_MS 2000->500)', 'RUN #111 start (ports-binary smoke, relay-0, ports OFF: wiring no-op check)')
d = d.replace('RUN#110', 'RUN#111')
d = d.replace("VICTORY_RELAY='1'", "VICTORY_RELAY='0'")
open(r'@WORK@\victory-cache\scripts\launch_r111.ps1', 'w', encoding='utf-8').write(d)
print(re.findall(r"VICTORY_RELAY='(\d)'", d), 'run111' in d, 'PORT_DESCRIPTORS' in d)
