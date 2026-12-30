import re
p = r'@WORK@\victory-cache\scripts\launch_r112b.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run112b.', 'run113.')
d = d.replace('RUN #112b start (ports test retry, pad off: relay-1 plus PORT_DESCRIPTORS=1)', 'RUN #113 start (plus WC_NO_BACK=1: skip copyback of big WC copies)')
d = d.replace('RUN#112b', 'RUN#113')
if "'VICTORY_WC_NO_BACK'" not in d:
    d = d.replace("'VICTORY_BURY_LAG',", "'VICTORY_BURY_LAG','VICTORY_WC_NO_BACK',")
d = d.replace("VICTORY_BURY_LAG='4'", "VICTORY_BURY_LAG='4'; VICTORY_WC_NO_BACK='1'")
# auto-start the 10s usage sampler detached (self-exits with the game)
anchor = "Add-Content (Join-Path $Cache 'setup-log.txt')"
sampler = "Start-Process powershell -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"@WORK@\\victory-cache\\scripts\\usageloop.ps1\" -Run \"run113\" -Every 10' -WindowStyle Hidden\n"
if 'usageloop.ps1' not in d:
    d = d.replace(anchor, sampler + anchor, 1)
open(r'@WORK@\victory-cache\scripts\launch_r113.ps1', 'w', encoding='utf-8').write(d)
print(re.findall(r"VICTORY_WC_NO_BACK='(\d)'", d), 'run113' in d, 'usageloop' in d)
