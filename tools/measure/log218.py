p = r'@WORK@\victory-cache\RUN_LOG.md'
d = open(p, encoding='utf-8').read()
d += '| 218 | R163 START: R162 base + VICTORY_WC_BAR=1 (WC title buffers >=1MiB one side in ReBAR VRAM, no PC side; judge shared GB + census CPU sides 524MB) | — | — | — | — | run163.err |\n'
open(p, 'w', encoding='utf-8').write(d)
print('logged')
