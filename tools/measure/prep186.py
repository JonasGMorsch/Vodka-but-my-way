import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r185.ps1',
            r'@WORK@\victory-cache\scripts\launch_r186.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r186.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run185', 'run186').replace('RUN#185', 'RUN#186')
d = d.replace('RUN #185 retry (VICTORY_MERGE_COMMIT=1: R184 crashed in boot/menu with no tripwire; isolating flake vs code)',
              'RUN #186 flag-ON retry (stride bug fixed: plan_host_lists now collects (base,len) under lock and shares the tested plan_wide worker)')
open(p, 'w', encoding='utf-8').write(d)
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 256 | R185 flag-ON: process vanished in boot/menu ~60s (NO exception, NO panic, NO tripwire; last line depth-texture views then "memory allocation of 1287042105344 bytes failed" (1.2TB)). Same root cause as R184: plan_host_lists wide path strode by size_of::<HostList> over &HostList array -> garbage steps -> garbage sizes. OWNED AS CODE BUG, not flake. Fix: collect (base,len) under brief serial locks, share tested plan_wide worker. | — (OOM abort) | — | — | — | run185.err |\n'
dd += '| 257 | R186 LAUNCHED (flag-ON with stride fix; single delta vs R185 is the fix. Expect boot clean + ~19.9 prison if beside execution is exact) | — | — | — | — | run186.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('staged+logged')
