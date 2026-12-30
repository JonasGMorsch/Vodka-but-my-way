import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r190.ps1',
            r'@WORK@\victory-cache\scripts\launch_r191.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r191.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run190', 'run191').replace('RUN#190', 'RUN#191')
d = d.replace("VICTORY_WINDOWS_BAR_MB='4096';", "VICTORY_WINDOWS_BAR_MB='3072';")
d = d.replace('RUN #190 pressure test 2 (WINDOWS_BAR_MB 6144->4096 on top of ROOM90: free ~2GB pinned windows for streaming; watch prison bus-read cost vs transit queue drain)',
              'RUN #191 pressure test 3 (WINDOWS_BAR_MB 4096->3072: usage 12.9 vs 90% line 12.67, 200MB over — one more push to open the gate)')
open(p, 'w', encoding='utf-8').write(d)
assert "WINDOWS_BAR_MB='3072'" in open(p, encoding='utf-8').read()
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 261 | R190 BAR4096: prison 20.4 med (20.9 max, best), transit 7.7 (20.5 max frame), dedicated max 12.9 (-0.6GB), queue mid oldest-waiting 1409->605 frames. No prison bus-read penalty. Usage 12.9 vs 90% line 12.67 — 200MB over. | 20.4 | 4.1 max | 12.9 max | run190.err |\n'
dd += '| 262 | R191 LAUNCHED (WINDOWS_BAR_MB 4096->3072 single delta on stack: open the gate, watch prison cost) | — | — | — | — | run191.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('staged+logged')
