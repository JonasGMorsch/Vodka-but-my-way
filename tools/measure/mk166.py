import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r163.ps1',
            r'@WORK@\victory-cache\scripts\launch_r166.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r166.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run163', 'run166').replace('RUN#163', 'RUN#166')
d = d.replace('RUN #163 start (R162 + WC_BAR=1)',
              'RUN #166 start (R163 + MIRROR_TALLY=1: size the mirror/keep/retire path)')
if "'VICTORY_MIRROR_TALLY'" not in d:
    d = d.replace("'VICTORY_WC_BAR',", "'VICTORY_WC_BAR','VICTORY_MIRROR_TALLY',", 1)
if "VICTORY_MIRROR_TALLY=" not in d:
    d = d.replace("VICTORY_WC_BAR='1';", "VICTORY_WC_BAR='1'; VICTORY_MIRROR_TALLY='1';")
open(p, 'w', encoding='utf-8').write(d)
print('keys:', "'VICTORY_MIRROR_TALLY'" in d, '| env:', "VICTORY_MIRROR_TALLY='1'" in d, '| run166:', d.count('run166'))
