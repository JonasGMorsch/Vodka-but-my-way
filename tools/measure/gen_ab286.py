"""A/B launchers on the R286 clean base: py -I gen_ab286.py RUN KEY [extra env "K=V;K2=V2"]"""
import re, sys
run, key = sys.argv[1], sys.argv[2]
extra = sys.argv[3] if len(sys.argv) > 3 else ''
src = open('launch_r286.ps1', encoding='utf-8-sig').read()
src = src.replace('run286', f'run{run}').replace('RUN #286', f'RUN #{run}').replace('RUN#286', f'RUN#{run}')
src = src.split('\n', 1)[1]
src = f'# R{run}: R286 clean base + in-run A/B VICTORY_AB=15,VICTORY_{key} (15 s phases; read with ab_phases.py {run}){" + " + extra if extra else ""}\n' + src
add = f"VICTORY_AB='15,VICTORY_{key}'; "
for kv in filter(None, extra.split(';')):
    k, v = kv.split('=', 1)
    add += f"VICTORY_{k}='{v}'; "
src = src.replace("VICTORY_TEXTURE_NO_WAIT='1';", add + "VICTORY_TEXTURE_NO_WAIT='1';", 1)
src = src.replace('if ($prisonSamples -ge 8)', 'if ($prisonSamples -ge 11)')
src = src.replace("if ($stable -ge 2) { $why = 'killed-static-scene'; break }", '# A/B: no static-scene kill (phases need prison time)')
src = src.replace('if ($el -ge 330)', 'if ($el -ge 900)')
src = src.replace('(CLEAN BASE)', f'(AB {key})')
assert src.count("VICTORY_AB='") == 1
open(f'launch_r{run}.ps1', 'w', encoding='utf-8-sig').write(src)
print('ok', run, key)
