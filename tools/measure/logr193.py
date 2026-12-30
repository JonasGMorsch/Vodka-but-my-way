pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 263 | R192 bank median: prison 18.9 med (20.8 max), transit 6.0 (0.7 min hitch), dedicated max 13.3. Does NOT confirm R190 20.4 — identical stack varies +-1.5 tonight (flag-off range across night: 18.5-20.4). No regression (profile identical: prep 36.5, copies 11.9, cb 4.9). BANK: R190 stack (ROOM90+BAR4096+dedup+refactor, flags off) at 20.0 med (R189 20.2, R190 20.4, R191 19.9, R192 18.9). Night closed: 10 runs, box + tester rest; morning = fresh-boot confirmation. | 18.9 | 4.3 max | 13.3 max | run192.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
