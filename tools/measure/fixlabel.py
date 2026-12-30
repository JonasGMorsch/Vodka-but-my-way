p = r'@WORK@\victory-cache\scripts\launch_r115.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('RUN #110 start (WAIT_MS 2000->500: drop slow pipelines instead of waiting)', 'RUN #115 start (REMOVE HOST_PRESSURE=1: unthrottle prefetch)')
open(p, 'w', encoding='utf-8').write(d)
print('label fixed:', 'RUN #115 start' in d)
