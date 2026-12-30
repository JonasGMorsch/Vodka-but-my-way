import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r186.ps1',
            r'@WORK@\victory-cache\scripts\launch_r187.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r187.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run186', 'run187').replace('RUN#186', 'RUN#187')
d = d.replace('RUN #186 flag-ON retry (stride bug fixed: plan_host_lists now collects (base,len) under lock and shares the tested plan_wide worker)',
              'RUN #187 plan-ONLY (plans+groups built and verified, execution fully serial: bisects the +9ms into planning vs beside-execution)')
d = d.replace("VICTORY_MERGE_COMMIT='1';", "VICTORY_MERGE_COMMIT='1'; VICTORY_MERGE_PLANONLY='1';")
open(p, 'w', encoding='utf-8').write(d)
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 257 | R186 flag-ON (stride fixed): CLEAN BOOT, no crash/panic, asserts held — beside math is CORRECT. But SLOWER: prison 18.0 med (vs 19.9), prep 45.7 (+9.2), copies same 11.2, textures 0.0. Overhead suspects: O(L^2) grouping with per-call Vec allocs, plan pass, merge replays, journal contention. No VRAM change (shared 4.1, dedicated 13.1). | 18.0 | 4.1 max | 13.1 max | run186.err |\n'
dd += '| 258 | R187 LAUNCHED (plan-ONLY: builds+verifies plans and groups, runs everything serially. Bisect: ~38-40 = execution/contention hog; ~45 = planning/grouping hog) | — | — | — | — | run187.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('staged+logged')
