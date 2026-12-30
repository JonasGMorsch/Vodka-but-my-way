import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r183.ps1',
            r'@WORK@\victory-cache\scripts\launch_r189.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r189.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run183', 'run189').replace('RUN#183', 'RUN#189')
d = d.replace("VICTORY_TEXTURE_ROOM_PERCENT='95';", "VICTORY_TEXTURE_ROOM_PERCENT='90';")
d = d.replace('RUN #183 flag-ON proof run (same binary, plans drive live traffic with assert tripwires)',
              'RUN #189 pressure test (TEXTURE_ROOM_PERCENT 95->90 single delta: does the 19k waiting queue drain?)')
open(p, 'w', encoding='utf-8').write(d)
assert "ROOM_PERCENT='90'" in open(p, encoding='utf-8').read()
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 260 | R189 LAUNCHED (TEXTURE_ROOM_PERCENT 95->90, single delta vs R183 banked 19.9: measures waiting-queue drain + transit fps + dedicated headroom. Kill-switch: revert env, no code delta) | — | — | — | — | run189.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('staged+logged')
