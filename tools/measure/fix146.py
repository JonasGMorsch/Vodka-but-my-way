p = r'@WORK@\victory-cache\scripts\launch_r146.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace("VICTORY_PORT_BUFFERS='1' VICTORY_QUEUE2='3';", "VICTORY_PORT_BUFFERS='1'; VICTORY_QUEUE2='3';")
open(p, 'w', encoding='utf-8').write(d)
import re
m = re.search(r"VICTORY_PORT_BUFFERS='1'; VICTORY_QUEUE2='3';", d)
print('fixed:', bool(m))
