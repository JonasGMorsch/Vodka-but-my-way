p = r'@WORK@\victory-cache\RUN_LOG.md'
d = open(p, encoding='utf-8').read()
d += '| 228 | R168 retire-batch triage: FULL 5min cap, NO crash, NO removal. Prison 18.2 (n=35) = R163 18.2 exactly. R167 confirmed boot flake. Retire-batch BANKED (safe, fps-neutral as sized: keeping slice was small). Shared max 4.4. | NO removal | prison+transit | cap | none | run168.err/.usage |\n'
open(p, 'w', encoding='utf-8').write(d)
print('logged')
