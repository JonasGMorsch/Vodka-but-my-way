import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r190.ps1',
            r'@WORK@\victory-cache\scripts\launch_r192.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r192.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run190', 'run192').replace('RUN#190', 'RUN#192')
d = d.replace('RUN #190 pressure test 2 (WINDOWS_BAR_MB 6144->4096 on top of ROOM90: free ~2GB pinned windows for streaming; watch prison bus-read cost vs transit queue drain)',
              'RUN #192 bank median (R190 stack repeat: ROOM90 + BAR4096 + dedup + refactor. Banks 20.4 prison if confirmed)')
open(p, 'w', encoding='utf-8').write(d)
assert 'run192' in open(p, encoding='utf-8').read()
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 262 | R191 BAR3072: prison 19.9 (-0.5 bus-read cost), transit 6.0 (-1.7), dedicated 12.9 (UNCHANGED — freed BAR refilled), shared 4.1->4.7 (+0.6GB evicted windows). Trade LOST on all fronts. Conclusion: windows belong in VRAM (R162 stood); eviction just shifts to shared + slows reads. REVERT to BAR4096. | 19.9 | 4.7 max | 12.9 max | run191.err |\n'
dd += '| 263 | R192 LAUNCHED (R190 stack repeat for bank median: expect 20.4 prison / 7.7 transit. Banks the ROOM90+BAR4096+dedup+refactor state on confirmation) | — | — | — | — | run192.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('staged+logged')
