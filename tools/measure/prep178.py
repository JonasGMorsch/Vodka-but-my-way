import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r177.ps1',
            r'@WORK@\victory-cache\scripts\launch_r178.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r178.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run177', 'run178').replace('RUN#177', 'RUN#178')
m = re.search(r'RUN #177[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #178 start (R177 retry after wedged transit: same old binary + R161 env)')
open(p, 'w', encoding='utf-8').write(d)
print('ready, run178:', d.count('run178'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 243 | R177 WEDGED in transit (0.5-1fps black, card 1%% busy, nothing queued 1014ms/frame, no removal, no progress): stuck run, killed. Same binary+env as 18.6 R164 — stall is state, not code. | killed (stuck) | transit | user-killed | run177.err (partial) |\n'
dd += '| 244 | R178 START (R177 retry: old r163 binary + R161 env, drift vs code split) | — | — | — | — | run178.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
