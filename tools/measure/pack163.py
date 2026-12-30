import shutil, subprocess, pathlib
base = pathlib.Path(r'@WORK@\to-team\r163-vram-20261129')
(based := base).mkdir(exist_ok=True)
(base / 'bin').mkdir(exist_ok=True)
(base / 'logs').mkdir(exist_ok=True)
(base / 'scripts').mkdir(exist_ok=True)
shutil.copy(r'@WORK@\victory-cache\backups\victory-r163.exe', base / 'bin' / 'victory.exe')
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r163.ps1', base / 'scripts' / 'launch_r163.ps1')
shutil.copy(r'@WORK@\victory-cache\logs\run162.err', base / 'logs' / 'run162-previous-qa.err')
for f in ['run163.err', 'run163.out', 'run163.usage', 'run163.threads.csv', 'run163.gpu.csv']:
    shutil.copy(r'@WORK@\victory-cache\logs\%s' % f, base / 'logs' / f)
print('files copied')
# play script: r162 template + WC_BAR
t = open(r'@WORK@\to-team\r162-vram-20261129\play_r162.ps1', encoding='utf-8').read()
t = t.replace('play_r162.ps1', 'play_r163.ps1')
t = t.replace('# R162 "low VRAM, windows gate 90" config, standalone for QA.',
              '# R163 "WC_BAR one-sided WC buffers" config, standalone for QA.')
t = t.replace("VICTORY_WINDOWS_BAR_PERCENT='90';",
              "VICTORY_WINDOWS_BAR_PERCENT='90'; VICTORY_WC_BAR='1';")
assert "VICTORY_WC_BAR='1'" in t
open(base / 'play_r163.ps1', 'w', encoding='utf-8').write(t)
print('play script written')
# timeline json
r = subprocess.run(['py', r'@WORK@\victory-cache\scripts\timeline_json.py',
                    'run156', 'run161', 'run162', 'run163'],
                   capture_output=True, text=True)
open(base / 'logs' / 'timeline_r156_r161_r162_r163.json', 'w', encoding='utf-8').write(r.stdout)
print('timeline json:', r.stderr.strip().replace('\n', ' | ')[:600])
