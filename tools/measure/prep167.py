import shutil, subprocess, pathlib
shutil.copy(r'@WORK@\victory-fork-privado-AMD-BR-main\target\release\victory.exe',
            r'@WORK@\victory-cache\backups\victory-r167.exe')
print('backup saved')
import re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r163.ps1',
            r'@WORK@\victory-cache\scripts\launch_r167.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r167.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run163', 'run167').replace('RUN#163', 'RUN#167')
m = re.search(r'RUN #163[^\n"\']*', d)
if m:
    d = m and d.replace(m.group(0), 'RUN #167 start (retire-batch binary on R163 env: one retire lock per submission)')
open(p, 'w', encoding='utf-8').write(d)
print('launcher ready, run167:', d.count('run167'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 224 | R166 MIRROR_TALLY verdict: prison 18.0 (tally overhead ~0.2). Mirror/frame summed threads: 89k calls (52k quick, 25k made anew), 239ms total = lock-wait 5.2 + noting 20.3 + making descriptors 31.8 + keeping 10.0 + unmaking 1.9. Lock already solved (MADE_LOCKS); keeping/noting/descriptor-making are the remaining. Retire-batch attacks keeping slice. | NO removal | prison | cap | none | run166.err |\n'
dd += '| 225 | R167 START: retire-batch binary on R163 env | — | — | — | — | run167.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
