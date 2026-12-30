p = r'@WORK@\victory-cache\RUN_LOG.md'
d = open(p, encoding='utf-8').read()
d += '| 219 | R163 WC_BAR=1 verdict: prison 18.2 (n=34) vs R162 18.4 (held, -0.2 noise), prep 39.5, NO removal. WC_BAR engaged (16+ bufs, 170MB+ one-sided in ReBAR). Task Manager shared 4.6->3.9 (usage max 4.3), RAM 26.1GB. Census: texture blocks 3200MB, staging 384MB. BANKED (memory lever, fps-neutral). | NO removal | prison+transit | cap | none | run163.err/.usage |\n'
d += '| 220 | R164 START: R161 config repeat (interleaved fps question vs R162) | — | — | — | — | run164.err |\n'
open(p, 'w', encoding='utf-8').write(d)
print('logged')
