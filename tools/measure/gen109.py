import re
p = r'@WORK@\victory-cache\scripts\launch_r108.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run108.', 'run109.')
d = d.replace('RUN #108 start (relay-1 plus RELAY_COPY=1: fetch on copy queue, copyback tax)', 'RUN #109 start (plus ROOM_FOR_BUFFERS=1 BUFFERS_MB=1536: klbf copyback datapoint)')
d = d.replace('RUN#108', 'RUN#109')
if "'VICTORY_CARD_BUFFERS_MB'" not in d:
    d = d.replace("'VICTORY_CARD_BUFFERS_MIN_KB',", "'VICTORY_CARD_BUFFERS_MIN_KB','VICTORY_CARD_BUFFERS_MB','VICTORY_CARD_ROOM_FOR_BUFFERS',")
d = d.replace("VICTORY_CARD_BUFFERS_MIN_KB='64'", "VICTORY_CARD_BUFFERS_MIN_KB='64'; VICTORY_CARD_BUFFERS_MB='1536'; VICTORY_CARD_ROOM_FOR_BUFFERS='1'")
open(r'@WORK@\victory-cache\scripts\launch_r109.ps1', 'w', encoding='utf-8').write(d)
print(re.findall(r"VICTORY_CARD_BUFFERS_MB='(\d+)'", d), re.findall(r"VICTORY_CARD_ROOM_FOR_BUFFERS='(\d)'", d))
print('run109' in d)
