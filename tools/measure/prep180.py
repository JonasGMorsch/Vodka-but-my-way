import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r170.ps1',
            r'@WORK@\victory-cache\scripts\launch_r180.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r180.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run170', 'run180').replace('RUN#170', 'RUN#180')
m = re.search(r'RUN #170.+', d)
if m:
    d = d.replace(m.group(0), 'RUN #180 (banked r170 env + range-precise once: refresh dedup survives unrelated title copies; kill-switch VICTORY_REFRESH_ONCE=0)')
open(p, 'w', encoding='utf-8').write(d)
print('ready, run180:', d.count('run180'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 246 | R180 QUEUED (banked r170 env + range-precise once/title_written_range, default on, kill VICTORY_REFRESH_ONCE=0; single delta vs banked: expect lists-steps/asking down, prison fps + VRAM/RAM verdict) | — | — | — | — | run180.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
