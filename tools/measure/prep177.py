import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r164.ps1',
            r'@WORK@\victory-cache\scripts\launch_r177.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r177.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run164', 'run177').replace('RUN#164', 'RUN#177')
m = re.search(r'RUN #164[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #177 start (R161 env + OLD r163 binary: drift vs code split)')
old = "Join-Path $Repo 'target\\release\\victory.exe'"
assert old in d, 'binary path pattern missing'
d = d.replace(old, r"'@WORK@\victory-cache\backups\victory-r163.exe'")
open(p, 'w', encoding='utf-8').write(d)
print('binary:', 'backups\\victory-r163.exe' in d, '| run177:', d.count('run177'))
import pathlib
print('r163 backup exists:', pathlib.Path(r'@WORK@\victory-cache\backups\victory-r163.exe').exists())
