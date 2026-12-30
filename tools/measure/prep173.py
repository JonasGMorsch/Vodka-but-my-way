import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r172.ps1',
            r'@WORK@\victory-cache\scripts\launch_r173.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r173.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run172', 'run173').replace('RUN#172', 'RUN#173')
m = re.search(r'RUN #172[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #173 start (DIAG+THIN+TIMELINE: split the 52ms behind-worker phases)')
open(p, 'w', encoding='utf-8').write(d)
print('launcher ok:', d.count('run173'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 237 | R172 DIAG+THIN: prison 17.5 (diag overhead). Preparing line: title-side submit only ~2ms (lists steps 1.6 + sending 0.3) — the 52ms serial work is ALL in the behind worker (victory-submit 73%). No split spans without TIMELINE. | NO removal | prison | cap | none | run172.err |\n'
dd += '| 238 | R173 START (DIAG+THIN+TIMELINE: behind-worker phase split) | — | — | — | — | run173.err + timeline |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
