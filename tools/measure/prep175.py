import shutil, re
shutil.copy(r'@WORK@\victory-fork-privado-AMD-BR-main\target\release\victory.exe',
            r'@WORK@\victory-cache\backups\victory-r175.exe')
print('r175 exe backed up')
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r170.ps1',
            r'@WORK@\victory-cache\scripts\launch_r175.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r175.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run170', 'run175').replace('RUN#170', 'RUN#175')
m = re.search(r'RUN #170[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #175 start (ONE_SEND reverted to gated-off: confirm return to 18.3)')
open(p, 'w', encoding='utf-8').write(d)
print('launcher ready, run175:', d.count('run175'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 240 | CODE ONE_SEND reverted to gated default (R174 regressed 17.6; mechanism engaged 29->17 sends but card idled more behind strict send; uniform-slowdown theory rejected on review: copies component rose too). Flag stays as kill switch only. check clean, suite 390/0. | — | — | — | — | (code+tests) |\n'
dd += '| 241 | R175 START (ONE_SEND reverted: confirm return to 18.3 banked baseline) | — | — | — | — | run175.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
