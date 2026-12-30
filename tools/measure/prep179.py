import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r176.ps1',
            r'@WORK@\victory-cache\scripts\launch_r179.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r179.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run176', 'run179').replace('RUN#176', 'RUN#179')
m = re.search(r'RUN #176[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #179 start (R161 env + current binary re-test: code vs drift verdict)')
open(p, 'w', encoding='utf-8').write(d)
print('ready, run179:', d.count('run179'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 245 | R179 QUEUED (R161 env + current binary re-test: if ~18.6 code clean/transient; if ~17.9 code owns it and bitmask gets bisected) | — | — | — | — | run179.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
