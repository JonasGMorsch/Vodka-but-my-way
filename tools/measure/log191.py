p = r'@WORK@\victory-cache\RUN_LOG.md'
d = open(p, encoding='utf-8').read()
d += '| 191 | R146 START: queue2 complete port measured (VICTORY_QUEUE2=3, both lanes; up-lane overlaps uploads, down-lane unblocks landing fetches; kill=unset) vs 8.6-8.9 baseline | — | — | — | — | run146.err |\n'
open(p, 'w', encoding='utf-8').write(d)
print('logged')
