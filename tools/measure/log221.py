p = r'@WORK@\victory-cache\RUN_LOG.md'
d = open(p, encoding='utf-8').read()
d += '| 221 | R164 R161-config repeat: prison 18.6 (n=34) vs R161 18.8 (-0.2 = noise). R161 config reproduces; R162 18.4 / R163 18.2 all inside run variance. BAR_PERCENT=90 costs nothing measurable. Shared max 6.4 (R161 had no WC_BAR/WC sides). NO removal. | NO removal | prison+transit | cap | none | run164.err/.usage |\n'
d += '| 222 | R165 START: R162 config repeat (close the fps question) | — | — | — | — | run165.err |\n'
open(p, 'w', encoding='utf-8').write(d)
print('logged')
