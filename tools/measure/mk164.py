import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r161.ps1',
            r'@WORK@\victory-cache\scripts\launch_r164.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r164.ps1'
d = open(p, encoding='utf-8').read()
assert 'run161' in d, 'unexpected r161 content'
d = d.replace('run161', 'run164').replace('RUN#161', 'RUN#164')
import re
m = re.search(r'RUN #161[^\n"\']*', d)
print('label found:', m.group(0)[:100] if m else 'NONE')
if m:
    d = d.replace(m.group(0), 'RUN #164 start (R161 config repeat for fps question)')
open(p, 'w', encoding='utf-8').write(d)
print('run164 refs:', d.count('run164'))
