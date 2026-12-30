p = r'@WORK@\victory-cache\RUN_LOG.md'
d = open(p, encoding='utf-8').read()
d = d.replace('| 184 | R145 START: residency repeat for median | — | — | — | — | run145.err |',
              '| 184 | R145 START: DIAG + TIMELINE the prologue stall (title stacks during 200-600ms frames; correlate stacks with slow-frame draws) | — | — | — | — | run145.err + timeline |')
open(p, 'w', encoding='utf-8').write(d)
print('logged')
