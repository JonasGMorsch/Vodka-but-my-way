import shutil, re
shutil.copy(r'@WORK@\victory-fork-privado-AMD-BR-main\target\release\victory.exe',
            r'@WORK@\victory-cache\backups\victory-r174.exe')
print('r174 exe backed up')
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r170.ps1',
            r'@WORK@\victory-cache\scripts\launch_r174.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r174.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run170', 'run174').replace('RUN#170', 'RUN#174')
m = re.search(r'RUN #170[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #174 start (ONE_SEND unconditional: single ExecuteCommandLists per submit, fewer card drains)')
open(p, 'w', encoding='utf-8').write(d)
print('launcher ready, run174:', d.count('run174'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 238 | CODE ONE_SEND unconditional (flag killed, always on; diag A/B kept): joined parts go in ONE ExecuteCommandLists call — fewer card drains/starts (~30us each). check clean, suite 390/0 @8t. | — | — | — | — | (code+tests) |\n'
dd += '| 239 | R174 START (ONE_SEND unconditional on R170 base: fewer sends, card fed better) | — | — | — | — | run174.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
