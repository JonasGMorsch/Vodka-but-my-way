import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r163.ps1',
            r'@WORK@\victory-cache\scripts\launch_r170.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r170.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run163', 'run170').replace('RUN#163', 'RUN#170')
m = re.search(r'RUN #163[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #170 start (same R169 binary, LOD back OFF: isolate code vs env after R169 transit wreck)')
open(p, 'w', encoding='utf-8').write(d)
print('launcher ready, run170:', d.count('run170'), '| LOD in env:', 'LEVELS_ON_DEMAND' in d)
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 231 | R169 verdict: prison 17.7 (-0.5), transit WRECKED 2.9 med (200-1100ms stalls, 120-150MB texture re-uploads, 100-1000ms missing), shared max 5.6, broken visuals. Cause: LEVELS_ON_DEMAND=1 (2.9GB levels unallocated; title churns whole re-uploads when tiles lack). Code fix (!reserved) proven by unit test and stays (default-off zero effect); ENV reverted. Retire-batch + bitmask NOT yet isolated — R170 same binary LOD-off decides. | NO removal | prison+transit | cap | none | run169.err/.usage |\n'
dd += '| 232 | R170 START: same binary, LOD off (isolate code vs env) | — | — | — | — | run170.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
