import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r142.ps1',
            r'@WORK@\victory-cache\scripts\launch_r145.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r145.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run142', 'run145').replace('RUN#142', 'RUN#145')
d = d.replace('RUN #142 start (DIAG + TIMELINE title-submit stacks, banked env)',
              'RUN #145 start (DIAG + TIMELINE the prologue stall: title stacks during 200-600ms frames)')
open(p, 'w', encoding='utf-8').write(d)
ok = ('target\\diag\\victory.exe' in d) and ('run145-timeline.txt' in d) and ('-Run "run145"' in d)
print('diag bin:', 'target\\diag\\victory.exe' in d)
print('timeline file:', 'run145-timeline.txt' in d)
print('sampler run:', '-Run "run145"' in d)
