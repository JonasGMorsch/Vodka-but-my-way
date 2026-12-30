import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r162.ps1',
            r'@WORK@\victory-cache\scripts\launch_r165.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r165.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run162', 'run165').replace('RUN#162', 'RUN#165')
m = re.search(r'RUN #162[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #165 start (R162 config repeat for fps question)')
open(p, 'w', encoding='utf-8').write(d)
print('r165 ready, run165 refs:', d.count('run165'))
