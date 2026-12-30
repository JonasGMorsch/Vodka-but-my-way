import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r182.ps1',
            r'@WORK@\victory-cache\scripts\launch_r183.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r183.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run182', 'run183').replace('RUN#182', 'RUN#183')
d = d.replace('RUN #182 start (exec_step refactor + merge slices, commit OFF: no-regression gate for 19-20fps state)',
              'RUN #183 start (grouped beside-commit wired, commit OFF: no-regression gate)')
open(p, 'w', encoding='utf-8').write(d)
shutil.copy(p, r'@WORK@\victory-cache\scripts\launch_r184.ps1')
q = r'@WORK@\victory-cache\scripts\launch_r184.ps1'
e = open(q, encoding='utf-8').read()
e = e.replace('run183', 'run184').replace('RUN#183', 'RUN#184')
e = e.replace('RUN #183 start (grouped beside-commit wired, commit OFF: no-regression gate)',
              'RUN #184 STAGED (VICTORY_MERGE_COMMIT=1: plans drive live traffic with assert tripwires)')
e = e.replace("VICTORY_MADE_LOCKS='1';", "VICTORY_MADE_LOCKS='1'; VICTORY_MERGE_COMMIT='1';")
open(q, 'w', encoding='utf-8').write(e)
print('both staged')
