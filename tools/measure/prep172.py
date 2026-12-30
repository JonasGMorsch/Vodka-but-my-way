import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r171.ps1',
            r'@WORK@\victory-cache\scripts\launch_r172.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r172.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run171', 'run172').replace('RUN#171', 'RUN#172')
import re
m = re.search(r'RUN #171[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #172 start (DIAG+THIN: preparing-per-frame breakdown of submit 40ms)')
d = d.replace("target\\release\\victory.exe", "target\\diag\\victory.exe")
open(p, 'w', encoding='utf-8').write(d)
print('diag:', 'target\\diag\\victory.exe' in d, '| run172:', d.count('run172'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 236 | R172 START (DIAG+THIN): preparing-per-frame breakdown under THIN (name the 40ms submit phases) | — | — | — | — | run172.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
