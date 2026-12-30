import shutil
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r187.ps1',
            r'@WORK@\victory-cache\scripts\launch_r188.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r188.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run187', 'run188').replace('RUN#187', 'RUN#188')
d = d.replace('RUN #187 plan-ONLY (plans+groups built and verified, execution fully serial: bisects the +9ms into planning vs beside-execution)',
              'RUN #188 plan-ONLY v2 (precomputed range sets + skip grouping below threshold: planning cost should collapse)')
open(p, 'w', encoding='utf-8').write(d)
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 258 | R187 plan-only: prison 17.4 med, prep 45.8 — SAME as full beside. Overhead is 100% planning/grouping (O(L^2) compatible with per-call Vec allocs), execution+contention net ~0. Fix: precompute PlanSets once per plan + skip grouping below wide threshold (behavior-identical: small groups run serial anyway). | 17.4 | 4.2 max | 13.5 max | run187.err |\n'
dd += '| 259 | R188 LAUNCHED (plan-only v2: expect prep back toward ~37 + planning delta only. If confirmed, beside execution is free and the only remaining cost is the journal centralization) | — | — | — | — | run188.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('staged+logged')
