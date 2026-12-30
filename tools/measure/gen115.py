import re
p = r'@WORK@\victory-cache\scripts\launch_r114.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run114.', 'run115.')
d = d.replace('RUN #114 start (REMOVE TITLE_PRIORITIES=0: streaming-pager boost)', 'RUN #115 start (REMOVE HOST_PRESSURE=1: unthrottle prefetch)')
d = d.replace('RUN#114', 'RUN#115')
d = d.replace("'VICTORY_HOST_PRESSURE',", "")
d = d.replace("VICTORY_HOST_PRESSURE='1'; ", "")
d = d.replace("VICTORY_HOST_PRESSURE='1'", "")
# prison-time cap: max ~8 min in prison regardless of drift (user-driven runs never go static)
d = d.replace("$stable = 0; $lastBand = ''", "$stable = 0; $lastBand = ''; $prisonSamples = 0")
d = d.replace("if ($b -ne $lastBand) {", "if ($b -eq 'prison') { $prisonSamples += 1 }\n  if ($prisonSamples -ge 8) { $why = 'cap-prison-time'; break }\n  if ($b -ne $lastBand) {")
open(r'@WORK@\victory-cache\scripts\launch_r115.ps1', 'w', encoding='utf-8').write(d)
print('HOST_PRESSURE' in d, 'run115' in d, 'prisonSamples' in d)
