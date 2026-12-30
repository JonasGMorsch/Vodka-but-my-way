import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r164.ps1',
            r'@WORK@\victory-cache\scripts\launch_r176.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r176.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run164', 'run176').replace('RUN#164', 'RUN#176')
m = re.search(r'RUN #164[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #176 start (R161 config re-run: drift check vs 18.6/18.8)')
open(p, 'w', encoding='utf-8').write(d)
print('ready, run176:', d.count('run176'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 242 | R176 START (R161 config re-run on current binary: drift check — box cool per user, R164 was 18.6) | — | — | — | — | run176.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
