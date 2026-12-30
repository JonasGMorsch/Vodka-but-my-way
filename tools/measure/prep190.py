import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r189.ps1',
            r'@WORK@\victory-cache\scripts\launch_r190.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r190.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run189', 'run190').replace('RUN#189', 'RUN#190')
d = d.replace("VICTORY_WINDOWS_BAR_MB='6144';", "VICTORY_WINDOWS_BAR_MB='4096';")
d = d.replace('RUN #189 pressure test (TEXTURE_ROOM_PERCENT 95->90 single delta: does the 19k waiting queue drain?)',
              'RUN #190 pressure test 2 (WINDOWS_BAR_MB 6144->4096 on top of ROOM90: free ~2GB pinned windows for streaming; watch prison bus-read cost vs transit queue drain)')
open(p, 'w', encoding='utf-8').write(d)
assert "WINDOWS_BAR_MB='4096'" in open(p, encoding='utf-8').read()
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 260 | R189 ROOM90: prison 20.2 med (best), transit 7.3 (5.5->7.3), dedicated max 13.5. Queue: 13-17k waiting THROUGH transit (oldest 1409 frames), drains in prison (161). Gate never opens in transit — usage pinned above the line. Next lever must free pinned VRAM first. | 20.2 | 4.3 max | 13.5 max | run189.err |\n'
dd += '| 261 | R190 LAUNCHED (WINDOWS_BAR_MB 6144->4096 single delta on ROOM90 stack: free pinned windows for streaming. Expects: dedicated down ~1-2GB, queue drains, prison may dip on bus reads) | — | — | — | — | run190.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('staged+logged')
