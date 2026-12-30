import re
d = open(r'@WORK@\victory-cache\scripts\launch_r171.ps1', encoding='utf-8').read()
env = {m.group(1): m.group(2) for m in re.finditer(r"VICTORY_([A-Z_0-9]+)='([^']*)'", d)}
for k in sorted(env):
    if any(s in k for s in ['ONE_SEND', 'ASK_EARLY', 'SUBMIT', 'JOIN', 'WIDE', 'LIGHT_REFRESH', 'REFRESH', 'HEAP_PASS', 'ASIDE']):
        print(k, '=', env[k])
