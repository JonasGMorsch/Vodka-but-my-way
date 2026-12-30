import re
p = r'@WORK@\victory-cache\scripts\launch_r109.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run109.', 'run110.')
d = d.replace('RUN #109 start (plus ROOM_FOR_BUFFERS=1 BUFFERS_MB=1536: klbf copyback datapoint)', 'RUN #110 start (WAIT_MS 2000->500: drop slow pipelines instead of waiting)')
d = d.replace('RUN#109', 'RUN#110')
d = d.replace("VICTORY_PIPELINE_WAIT_MS='2000'", "VICTORY_PIPELINE_WAIT_MS='500'")
open(r'@WORK@\victory-cache\scripts\launch_r110.ps1', 'w', encoding='utf-8').write(d)
print(re.findall(r"VICTORY_PIPELINE_WAIT_MS='(\d+)'", d), 'run110' in d)
