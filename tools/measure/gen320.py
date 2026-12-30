B = chr(92)
p = B.join(['D:', 'Games', 'work', 'victory-cache', 'scripts'])
src = open(p + B + 'launch_r274.ps1', encoding='utf-8-sig').read()
old = "(Join-Path $Repo 'target" + B + "release" + B + "victory.exe')"
assert src.count(old) == 1, 'exe'
src = src.replace(old, "'" + B.join(['D:', 'Games', 'work', 'to-team', 'fixes-20261201', 'bin', 'victory.exe']) + "'")
import re
n = len(re.findall('run274', src)); print('run274 refs', n)
out = src.replace('run274', 'run320').replace('r274', 'r320').replace('#274', '#320')
lines = out.split('\n')
lines[0] = '# R320: friend package fixes-20261201 bin/victory.exe (12/01 13:38) + its R274 env, our save. Decal check: does the OLD binary show INMATE here?'
open(p + B + 'launch_r320.ps1', 'w', encoding='utf-8-sig').write('\n'.join(lines))
print('ok')
